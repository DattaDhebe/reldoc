import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.DigestInputStream;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.HexFormat;
import java.util.zip.ZipFile;

// JDK 17 source launcher. This only handles the benchmark's pinned inputs.
class Reference {
    private static final String TOOL_SHA256 =
        "a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29";

    static void extractTool(Path jar, String binary, Path output) throws Exception {
        var digest = MessageDigest.getInstance("SHA-256");
        try (var stream = new DigestInputStream(Files.newInputStream(jar), digest)) {
            stream.transferTo(OutputStream.nullOutputStream());
        }
        if (!TOOL_SHA256.equals(HexFormat.of().formatHex(digest.digest()))) {
            throw new IllegalArgumentException("Unexpected bundletool SHA-256");
        }
        try (var zip = new ZipFile(jar.toFile());
             var source = zip.getInputStream(zip.getEntry(binary))) {
            Files.copy(source, output);
        }
    }

    // One TSV record per input, including a blank record for a Java-only app.
    static String libraries(String apk) throws Exception {
        try (var zip = new ZipFile(apk)) {
            if (zip.size() > 150_000 || zip.getEntry("AndroidManifest.xml") == null) {
                throw new IllegalArgumentException("Unexpected APK layout");
            }
            var names = new HashSet<String>();
            var entries = zip.entries();
            while (entries.hasMoreElements()) {
                var path = entries.nextElement().getName();
                if (path.startsWith("lib/") && path.matches("lib/[^/]+/[^/]+\\.so")) {
                    if (!path.matches("lib/[a-zA-Z0-9._+-]+/[a-zA-Z0-9._+-]+\\.so") || !names.add(path)) {
                        throw new IllegalArgumentException("Ambiguous native library path");
                    }
                }
            }
            return String.join("\t", names.stream().sorted().toList());
        }
    }

    public static void main(String[] args) throws Exception {
        extractTool(Path.of(args[0]), args[1], Path.of(args[2]));
        var input = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        String apk;
        while ((apk = input.readLine()) != null) {
            System.out.println(libraries(apk));
        }
    }
}
