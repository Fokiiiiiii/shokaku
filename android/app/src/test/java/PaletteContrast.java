package sh.foki.shokaku;

final class PaletteContrast {
    public static void main(String[] args) {
        for (Palette palette : new Palette[]{Palette.DARK, Palette.LIGHT}) {
            for (int background : new int[]{palette.ground(), palette.band(), palette.tonal()}) {
                verify(palette.ink(), background);
                verify(palette.sub(), background);
            }
            verify(palette.onBrand(), palette.brand());
            verify(palette.up(), palette.band());
            verify(palette.boot(), palette.band());
            verify(palette.bad(), palette.band());
        }
    }

    private static void verify(int text, int background) {
        double a = luminance(text);
        double b = luminance(background);
        double ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
        if (ratio < 4.5) throw new AssertionError(String.format("%08x/%08x: %.2f", text, background, ratio));
    }

    private static double luminance(int color) {
        return 0.2126 * channel(color >> 16) + 0.7152 * channel(color >> 8) + 0.0722 * channel(color);
    }

    private static double channel(int value) {
        double s = (value & 255) / 255.0;
        return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
    }
}
