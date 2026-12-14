package io.github.pocketnative;

import java.io.File;
import java.util.Locale;

/** Per-title timing on the RG DDS. Unknown titles keep the upstream timing. */
final class Girdenia {
    private Girdenia() {}

    static int phase(File folder) {
        if (folder == null || new File(folder, "data/stock-runtime.flag").isFile()) {
            return -1;
        }
        return defaultPhase(folder.getName());
    }

    static int defaultPhase(String id) {
        switch (id.toUpperCase(Locale.ROOT)) {
            case "000400000008F900": // Ocarina of Time 3D
            case "00040000000D6E00": // Majora's Mask 3D
            case "0004000000089F00": // Super Mario 3D Land
                return 2000;
            case "0004000000137E00": // New Super Mario Bros. 2
            case "00040000000EC300": // A Link Between Worlds
            case "000400000017D500": // Hyrule Warriors Legends
            case "00040000000A0000": // Resident Evil Revelations
                return 4800;
            default:
                return -1;
        }
    }
}
