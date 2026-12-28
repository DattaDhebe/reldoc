// Run by the JDK 17 source launcher against the digest-verified bundletool JAR.
// The only input on stdin is a generated work directory name, never a user path.
import com.android.tools.build.bundletool.commands.ExtractApksCommand;
import com.android.tools.build.bundletool.commands.GetSizeCommand;
import com.android.tools.build.bundletool.flags.FlagParser;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;

final class Select {
    private static String select(Path job) {
        String apks = "--apks=build.apks";
        String spec = "--device-spec=" + job.resolve("profile.json");
        try {
            ExtractApksCommand.fromFlags(new FlagParser().parse("extract-apks",
                apks, spec, "--output-dir=" + job.resolve("splits"))).execute();
        } catch (RuntimeException failure) {
            return "extract-error";
        }
        // Ask the same command for the undimensioned CSV. Rust validates both
        // the CSV and the extracted APKs. Keep the splits if only sizing fails.
        ByteArrayOutputStream data = new ByteArrayOutputStream();
        try (PrintStream out = new PrintStream(data, false, StandardCharsets.UTF_8)) {
            GetSizeCommand.fromFlags(new FlagParser().parse("get-size", "total",
                apks, spec)).getSizeTotal(out);
        } catch (RuntimeException failure) {
            return "size-error";
        }
        if (data.size() > 65536) return "size-error";
        return "ok\n" + data.toString(StandardCharsets.UTF_8);
    }

    public static void main(String[] args) throws IOException {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.US_ASCII));
        for (String name; (name = in.readLine()) != null;) {
            if (!name.matches("selected-[a-zA-Z0-9_-]+")) throw new IOException();
            Path job = Path.of(name);
            Path result = job.resolve("result.tmp");
            Files.writeString(result, select(job), StandardCharsets.UTF_8);
            // The result becomes visible only after every stream is closed.
            Files.move(result, job.resolve("result"));
        }
    }
}
