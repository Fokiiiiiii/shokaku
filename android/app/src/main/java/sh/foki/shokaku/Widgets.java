package sh.foki.shokaku;

import android.content.Context;
import android.graphics.Typeface;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

final class Widgets {
    static final int MATCH = ViewGroup.LayoutParams.MATCH_PARENT;
    static final int WRAP = ViewGroup.LayoutParams.WRAP_CONTENT;
    final Context context;
    final Palette palette;

    Widgets(Context context, Palette palette) {
        this.context = context;
        this.palette = palette;
    }

    int dp(float value) { return UiKit.dp(context, value); }

    LinearLayout.LayoutParams params(int width, int height) {
        return new LinearLayout.LayoutParams(width, height);
    }

    LinearLayout column() {
        LinearLayout layout = new LinearLayout(context);
        layout.setOrientation(LinearLayout.VERTICAL);
        return layout;
    }

    TextView text(CharSequence value, float sp, int color) {
        return UiKit.text(context, value, sp, color);
    }

    TextView headline(CharSequence value) {
        TextView view = text(value, 22, palette.ink());
        view.setTypeface(UiKit.display());
        view.setAccessibilityHeading(true);
        return view;
    }

    TextView mono(CharSequence value, float sp, int color) {
        TextView view = text(value, sp, color);
        view.setTypeface(Typeface.MONOSPACE);
        return view;
    }

    View space(float height) {
        View view = new View(context);
        view.setLayoutParams(params(MATCH, dp(height)));
        return view;
    }

    View divider() { return UiKit.divider(context, palette.rule()); }

    LinearLayout topBar(CharSequence title, Runnable back, Runnable settings, CharSequence backLabel, CharSequence settingsLabel) {
        LinearLayout bar = new LinearLayout(context);
        bar.setGravity(Gravity.CENTER_VERTICAL);
        TextView label = back == null ? text(title, 15, palette.sub()) : headline(title);
        label.setTypeface(UiKit.display());
        bar.addView(label, new LinearLayout.LayoutParams(0, WRAP, 1));
        if (back != null) bar.addView(button(UiKit.LINK, backLabel, back));
        if (settings != null) bar.addView(button(UiKit.LINK, settingsLabel, settings));
        bar.setMinimumHeight(dp(48));
        return bar;
    }

    Button button(int style, CharSequence label, Runnable action) {
        Button button = UiKit.button(context, palette, style, label);
        button.setOnClickListener(v -> action.run());
        return button;
    }
}
