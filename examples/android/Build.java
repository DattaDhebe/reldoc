// MIT. Run from the checkout with JDK 17 and bundletool 1.18.3 on the class path.
// This resource-free app has native code only. Use the same protobuf classes
// as aapt2 and bundletool, then run bundletool's real build-bundle command.
import com.android.aapt.Resources.Item;
import com.android.aapt.Resources.Primitive;
import com.android.aapt.Resources.XmlAttribute;
import com.android.aapt.Resources.XmlElement;
import com.android.aapt.Resources.XmlNamespace;
import com.android.aapt.Resources.XmlNode;
import com.android.tools.build.bundletool.commands.BuildApksCommand;
import com.android.tools.build.bundletool.commands.BuildApksCommand.ApkBuildMode;
import com.android.tools.build.bundletool.commands.BuildBundleCommand;
import static com.android.tools.build.bundletool.model.AndroidManifest.*;
import com.google.common.collect.ImmutableList;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.LocalDateTime;
import java.util.*;
import java.util.zip.*;

class Build {
    static final String ANDROID = "http://schemas.android.com/apk/res/android";

    static XmlAttribute attr(String name, int id, Object value) {
        var item = Item.newBuilder();
        if (value instanceof Integer n) {
            item.setPrim(Primitive.newBuilder().setIntDecimalValue(n));
        } else if (value instanceof Boolean b) {
            item.setPrim(Primitive.newBuilder().setBooleanValue(b));
        } else {
            item.setStr(com.android.aapt.Resources.String.newBuilder().setValue(value.toString()));
        }
        return XmlAttribute.newBuilder().setNamespaceUri(ANDROID).setName(name)
            .setResourceId(id).setCompiledItem(item).setValue(value.toString()).build();
    }

    static byte[] manifest(int version) {
        var root = XmlElement.newBuilder().setName("manifest")
            .addNamespaceDeclaration(XmlNamespace.newBuilder().setPrefix("android").setUri(ANDROID))
            .addAttribute(XmlAttribute.newBuilder().setName("package").setValue("org.reldoc.sample"))
            .addAttribute(attr("versionCode", VERSION_CODE_RESOURCE_ID, version))
            .addAttribute(attr("versionName", VERSION_NAME_RESOURCE_ID, "1." + version));
        root.addChild(XmlNode.newBuilder().setElement(XmlElement.newBuilder().setName("uses-sdk")
            .addAttribute(attr("minSdkVersion", MIN_SDK_VERSION_RESOURCE_ID, 23))
            .addAttribute(attr("targetSdkVersion", TARGET_SDK_VERSION_RESOURCE_ID, 35))));
        root.addChild(XmlNode.newBuilder().setElement(XmlElement.newBuilder().setName("application")
            .addAttribute(attr("hasCode", HAS_CODE_RESOURCE_ID, false))));
        return XmlNode.newBuilder().setElement(root).build().toByteArray();
    }

    static String run(String... argv) throws Exception {
        var process = new ProcessBuilder(argv).redirectError(ProcessBuilder.Redirect.INHERIT).start();
        String out = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (process.waitFor() != 0) throw new IllegalStateException("Failed to run " + argv[0]);
        return out.strip();
    }

    static byte[] compile(Path dir, Path lld, String target, String variant) throws Exception {
        Path obj = dir.resolve("native.o");
        String name = variant.equals("anchor") ? "libanchor.so" : "libvoice.so";
        Path lib = dir.resolve(name);
        run("rustc", "--edition=2021", "--crate-type=lib", "--emit=obj", "--target", target,
            "-Cpanic=abort", "-Copt-level=s", "-Crelocation-model=pic", "--cfg", variant,
            "-o", obj.toString(), "examples/android/native.rs");
        run(lld.toString(), "-flavor", "gnu", "-shared", "--no-undefined", "-z",
            "max-page-size=16384", "-soname", name, "-o", lib.toString(), obj.toString());
        return Files.readAllBytes(lib);
    }

    static void build(Path dir, String name, int version, Map<String, byte[]> files) throws Exception {
        Path module = dir.resolve("base.zip");
        files.put("manifest/AndroidManifest.xml", manifest(version));
        try (var zip = new ZipOutputStream(Files.newOutputStream(module))) {
            for (var e : files.entrySet()) {
                var entry = new ZipEntry(e.getKey());
                entry.setTimeLocal(LocalDateTime.of(2000, 1, 1, 0, 0));
                zip.putNextEntry(entry);
                zip.write(e.getValue());
                zip.closeEntry();
            }
        }
        BuildBundleCommand.builder().setModulesPaths(ImmutableList.of(module))
            .setOutputPath(dir.resolve(name + ".aab")).build().execute();
        System.out.println("Built " + name + ".aab");
    }

    // Extra unsigned inputs for the binary XML reader and partial-set rejection.
    // They never participate in the device comparisons.
    static void apk(Path dir, ApkBuildMode mode, String entry, String filename) throws Exception {
        Path apks = dir.resolve("standalone-tests.apks");
        BuildApksCommand.builder().setBundlePath(dir.resolve("good.aab")).setApkBuildMode(mode)
            .setOutputFile(apks).build().execute();
        try (var zip = new ZipFile(apks.toFile());
             var data = zip.getInputStream(zip.getEntry(entry))) {
            Files.copy(data, dir.resolve(filename));
        }
        Files.delete(apks);
    }

    public static void main(String[] args) throws Exception {
        // The Windows Java 17 launcher can lose Unicode characters in argv.
        // Tests use the Unicode environment block for international paths.
        String output = args.length == 1 ? args[0] : System.getenv("RELDOC_SAMPLE_DIR");
        if (output == null) throw new IllegalArgumentException("Provide a new output directory");
        Path dir = Path.of(output).toAbsolutePath();
        Files.createDirectories(dir.getParent());
        Files.createDirectory(dir);
        String host = run("rustc", "-vV").lines().filter(s -> s.startsWith("host: "))
            .findFirst().orElseThrow().substring(6);
        Path lld = Path.of(run("rustc", "--print", "sysroot"), "lib", "rustlib", host, "bin",
            host.contains("windows") ? "rust-lld.exe" : "rust-lld");
        var files = new TreeMap<String, byte[]>();
        var targets = Map.of("arm64-v8a", "aarch64-linux-android",
            "armeabi-v7a", "armv7-linux-androideabi", "x86_64", "x86_64-linux-android");
        for (var target : targets.entrySet()) {
            String prefix = "lib/" + target.getKey() + "/";
            // Preserve an ARMv7 split even when the voice library is missing.
            files.put(prefix + "libanchor.so", compile(dir, lld, target.getValue(), "anchor"));
            files.put(prefix + "libvoice.so", compile(dir, lld, target.getValue(), "voice"));
        }
        build(dir, "good", 1, files);
        var armv7 = files.remove("lib/armeabi-v7a/libvoice.so");
        build(dir, "broken", 2, files);
        files.put("lib/armeabi-v7a/libvoice.so", armv7);
        build(dir, "fixed", 3, files);
        files.put("lib/arm64-v8a/libvoice.so", compile(dir, lld, targets.get("arm64-v8a"), "large"));
        build(dir, "growth", 1, files);
        apk(dir, ApkBuildMode.UNIVERSAL, "universal.apk", "universal.apk");
        apk(dir, ApkBuildMode.DEFAULT, "splits/base-master.apk", "partial.apk");
        for (String name : List.of("base.zip", "native.o", "libanchor.so", "libvoice.so"))
            Files.delete(dir.resolve(name));
    }
}
