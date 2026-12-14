package sh.foki.shokaku;

final class ProgressSteps {
    static final int OFF = 0;
    static final int UP = 1;
    static final int BOOT = 2;
    static final int BAD = 3;

    static int stringFor(int state) {
        return switch (state) {
            case UP -> R.string.status_running;
            case BOOT -> R.string.status_starting;
            case BAD -> R.string.status_error;
            default -> R.string.status_stopped;
        };
    }
}
