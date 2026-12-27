// Independent fixture measurements. Run in source-file mode with the pinned
// bundletool JAR. The only inputs are the sample builds and the pinned APK.
import com.android.tools.build.bundletool.commands.BuildApksCommand;
import com.android.tools.build.bundletool.commands.ExtractApksCommand;
import com.android.tools.build.bundletool.commands.GetSizeCommand;
import com.android.tools.build.bundletool.model.Password;
import com.android.tools.build.bundletool.model.SigningConfiguration;
import com.google.gson.Gson;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.LocalDateTime;
import java.util.*;
import java.util.zip.*;

class Reference {
    static final Path DIR = Path.of(System.getenv("RELDOC_SAMPLE_DIR"));

    static List<String> libraries(Path apk) throws IOException {
        try (var zip = new ZipFile(apk.toFile())) {
            return zip.stream().map(ZipEntry::getName)
                .filter(name -> name.startsWith("lib/") && name.endsWith(".so")).sorted().toList();
        }
    }

    // These temporary ZIP copies have invalid signatures and are never run.
    // Use stored entries and fixed timestamps so the copies are reproducible.
    static void omit(Path input, Path output, Set<String> omitted) throws IOException {
        try (var source = new ZipFile(input.toFile());
             var copy = new ZipOutputStream(Files.newOutputStream(output, StandardOpenOption.CREATE_NEW))) {
            for (var entry : Collections.list(source.entries())) {
                if (omitted.contains(entry.getName())) continue;
                var dest = new ZipEntry(entry.getName());
                dest.setTimeLocal(LocalDateTime.of(2000, 1, 1, 0, 0));
                dest.setMethod(ZipEntry.STORED);
                dest.setSize(entry.getSize());
                dest.setCrc(entry.getCrc());
                copy.putNextEntry(dest);
                try (var data = source.getInputStream(entry)) {
                    data.transferTo(copy);
                }
                copy.closeEntry();
            }
        }
    }

    static Object measure(Path apks, String profile) throws IOException {
        Path spec = Path.of("examples/devices", profile + ".json");
        Path selected = DIR.resolve(apks.getFileName() + "-" + profile);
        var splits = ExtractApksCommand.builder().setApksArchivePath(apks).setDeviceSpec(spec)
            .setOutputDirectory(selected).build().execute();
        var nativePaths = new TreeMap<String, List<String>>();
        for (Path split : splits) {
            nativePaths.put(split.getFileName().toString(), libraries(split));
        }
        var csv = new ByteArrayOutputStream();
        try (var out = new PrintStream(csv, true, StandardCharsets.UTF_8)) {
            GetSizeCommand.builder().setApksArchivePath(apks).setDeviceSpec(spec)
                .setGetSizeSubCommand(GetSizeCommand.GetSizeSubcommand.TOTAL).build().getSizeTotal(out);
        }
        return Map.of("splits", nativePaths, "size", csv.toString(StandardCharsets.UTF_8));
    }

    public static void main(String[] profiles) throws Exception {
        var results = new TreeMap<String, Object>();
        var password = Optional.of(Password.createForTest("reldoc-sample"));
        var signing = SigningConfiguration.extractFromKeystore(
            Path.of("examples/android/public-test-only.p12"), "public-test-only", password, password);
        for (String name : List.of("good", "broken", "fixed", "growth")) {
            Path apks = DIR.resolve(name + ".apks");
            BuildApksCommand.builder().setBundlePath(DIR.resolve(name + ".aab"))
                .setOutputFile(apks).setSigningConfiguration(signing).build().execute();
            var observations = new TreeMap<String, Object>();
            for (String profile : profiles) observations.put(profile, measure(apks, profile));
            results.put(name, observations);
        }

        Path apk = Path.of(System.getenv("RELDOC_FLUTTER_APK"));
        results.put("original", libraries(apk));
        String app = "lib/arm64-v8a/libapp.so", engine = "lib/arm64-v8a/libflutter.so";
        var removals = Map.of("app", Set.of(app), "engine", Set.of(engine), "both", Set.of(app, engine));
        for (var mutation : removals.entrySet()) {
            Path output = DIR.resolve(mutation.getKey() + ".apk");
            omit(apk, output, mutation.getValue());
            results.put(mutation.getKey(), libraries(output));
        }
        Files.writeString(DIR.resolve("reference.json"), new Gson().toJson(results));
    }
}
