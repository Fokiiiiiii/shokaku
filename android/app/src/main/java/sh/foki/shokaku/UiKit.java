package sh.foki.shokaku;

import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.StateListDrawable;
import android.provider.Settings;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

final class UiKit {
    static final int PRIMARY = 0;
    static final int TONAL = 1;
    static final int OUTLINE = 2;
    static final int LINK = 3;

    static int dp(Context context, float value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }

    static Typeface display() {
        return Typeface.create("sans-serif-medium", Typeface.NORMAL);
    }

    static boolean animationsEnabled(Context context) {
        try {
            return Settings.Global.getFloat(context.getContentResolver(),
                Settings.Global.ANIMATOR_DURATION_SCALE, 1f) != 0f;
        } catch (RuntimeException ignored) {
            return true;
        }
    }

    static int stateColor(Palette palette, int state) {
        return switch (state) {
            case ProgressSteps.UP -> palette.up();
            case ProgressSteps.BOOT -> palette.boot();
            case ProgressSteps.BAD -> palette.bad();
            default -> palette.sub();
        };
    }

    static TextView text(Context context, CharSequence value, float sp, int color) {
        TextView view = new TextView(context);
        view.setText(value);
        view.setTextSize(sp);
        view.setTextColor(color);
        view.setIncludeFontPadding(false);
        return view;
    }

    static View divider(Context context, int color) {
        View view = new View(context);
        view.setBackgroundColor(color);
        view.setLayoutParams(new LinearLayout.LayoutParams(-1, dp(context, 1)));
        return view;
    }

    static void label(View view, CharSequence value) {
        if (view instanceof TextView text) text.setText(value);
        view.setContentDescription(value);
    }

    static Button button(Context context, Palette palette, int style, CharSequence label) {
        Button button = new Button(context);
        button.setAllCaps(false);
        button.setStateListAnimator(null);
        button.setMinimumHeight(dp(context, 48));
        button.setMinHeight(dp(context, 48));
        button.setMinWidth(0);
        button.setMinimumWidth(0);
        button.setPadding(dp(context, 16), dp(context, 8), dp(context, 16), dp(context, 8));
        button.setGravity(Gravity.CENTER);
        button.setTextSize(style == PRIMARY ? 16 : 15);
        button.setTypeface(display());
        label(button, label);

        int ink = style == PRIMARY ? palette.onBrand() : palette.ink();
        button.setTextColor(new ColorStateList(
            new int[][]{{-android.R.attr.state_enabled}, {}}, new int[]{palette.sub(), ink}));
        int fill = style == PRIMARY ? palette.brand() : style == TONAL ? palette.tonal() : Color.TRANSPARENT;
        int outline = style == OUTLINE ? palette.sub() : Color.TRANSPARENT;
        StateListDrawable background = new StateListDrawable();
        int radius = dp(context, 12);
        background.addState(new int[]{-android.R.attr.state_enabled}, rect(palette.tonal(), radius, 0, 0));
        background.addState(new int[]{android.R.attr.state_focused}, rect(fill, radius, palette.focus(), dp(context, 2)));
        int pressed = style == PRIMARY ? blend(fill, Color.BLACK, 0.16f) : palette.tonal();
        background.addState(new int[]{android.R.attr.state_pressed}, rect(pressed, radius, outline, dp(context, 1)));
        background.addState(new int[]{}, rect(fill, radius, outline, dp(context, 1)));
        button.setBackground(background);
        return button;
    }

    static GradientDrawable rect(int fill, float radius, int stroke, int width) {
        GradientDrawable drawable = new GradientDrawable();
        drawable.setColor(fill);
        drawable.setCornerRadius(radius);
        if (width > 0 && stroke != Color.TRANSPARENT) drawable.setStroke(width, stroke);
        return drawable;
    }

    static int blend(int base, int over, float amount) {
        return Color.rgb(
            Math.round(Color.red(base) + (Color.red(over) - Color.red(base)) * amount),
            Math.round(Color.green(base) + (Color.green(over) - Color.green(base)) * amount),
            Math.round(Color.blue(base) + (Color.blue(over) - Color.blue(base)) * amount));
    }
}
