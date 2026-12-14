package sh.foki.shokaku;

record Palette(boolean dark, int ground, int band, int rule, int ink, int sub, int brand,
               int onBrand, int up, int boot, int bad, int tonal, int focus) {
    static final String THEME_SYSTEM = "system";
    static final String THEME_DARK = "dark";
    static final String THEME_LIGHT = "light";

    static final Palette DARK = new Palette(true,
        0xFF14161A, 0xFF1C1F24, 0xFF2A2E35, 0xFFECEEF1, 0xFF9AA2AD, 0xFFC33F2B,
        0xFFFFFFFF, 0xFF4CC38A, 0xFFF0B04A, 0xFFFF7B6E, 0xFF25292F, 0xFFECEEF1);

    static final Palette LIGHT = new Palette(false,
        0xFFF6F4F1, 0xFFEEEBE6, 0xFFDAD4CB, 0xFF24201E, 0xFF5C534E, 0xFFAF3625,
        0xFFFFFFFF, 0xFF146747, 0xFF794A09, 0xFFA2342A, 0xFFE8E2DC, 0xFF413934);
}
