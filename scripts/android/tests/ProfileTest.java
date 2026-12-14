package io.github.pocketnative;

import java.nio.file.Files;
import java.nio.file.Path;

public final class ProfileTest {
    public static void main(String[] args) throws Exception {
        Path root = Files.createTempDirectory("girdenia");
        Path game = root.resolve("0004000000137e00");
        Path data = Files.createDirectories(game.resolve("data"));
        Path flag = data.resolve("stock-runtime.flag");
        try {
            if (Girdenia.phase(game.toFile()) != 4800) throw new AssertionError("fast");
            Files.createFile(flag);
            if (Girdenia.phase(game.toFile()) != -1) throw new AssertionError("fallback");
            Files.delete(flag);
            if (Girdenia.phase(game.toFile()) != 4800) throw new AssertionError("restore");
            if (Girdenia.defaultPhase("000400000008F900") != 2000) throw new AssertionError("30 fps");
            if (Girdenia.defaultPhase("unknown") != -1) throw new AssertionError("unknown");
        } finally {
            Files.deleteIfExists(flag);
            Files.delete(data);
            Files.delete(game);
            Files.delete(root);
        }
    }
}
