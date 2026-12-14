package sh.foki.shokaku;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.res.Configuration;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.StateListDrawable;
import android.net.Uri;
import android.net.VpnService;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.provider.Settings;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.inputmethod.InputMethodManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import java.io.File;
import java.util.Date;
import java.util.Locale;
import java.util.concurrent.Executors;
import java.util.concurrent.ExecutorService;

import static sh.foki.shokaku.Widgets.MATCH;
import static sh.foki.shokaku.Widgets.WRAP;

public final class MainActivity extends Activity {
    private enum Screen { MAIN, SETTINGS, ACCOUNT, DISPLAY, LANGUAGE, DIAGNOSTICS }

    private static final int VPN_PERMISSION = 1;
    private static final int SAVE_LOGS = 2;
    private static final int INSTALL_PERMISSION = 3;
    private static final long PLAY_TIMEOUT_MS = 180_000;
    private static final ExecutorService IO = Executors.newSingleThreadExecutor();
    static boolean foreground;

    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Runnable tick = new Runnable() {
        @Override public void run() {
            advancePlay();
            refreshVpnButton();
            if (foreground) handler.postDelayed(this, 250);
        }
    };
    private Screen screen = Screen.MAIN;
    private Widgets widgets;
    private Palette palette;
    private View dot;
    private Button play;
    private TextView status;
    private TextView detail;
    private boolean playing;
    private boolean prompting;
    private boolean vpnRequested;
    private boolean installed;
    private long deadline;
    private int issue;
    private String updateTag;
    private boolean updateBusy;

    @Override protected void attachBaseContext(Context base) {
        String language = ServerService.settings(base).getString("language", "system");
        if (!"system".equals(language)) {
            Configuration config = new Configuration(base.getResources().getConfiguration());
            config.setLocale(Locale.forLanguageTag(language));
            base = base.createConfigurationContext(config);
        }
        super.attachBaseContext(base);
    }

    @Override protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        if (saved != null) {
            screen = Screen.valueOf(saved.getString("screen", Screen.MAIN.name()));
            playing = saved.getBoolean("playing");
            prompting = saved.getBoolean("prompting");
            vpnRequested = saved.getBoolean("requested");
            deadline = saved.getLong("deadline");
            issue = saved.getInt("issue");
            updateTag = saved.getString("update");
        }
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(0, this::goBack);
        }
        render();
    }

    @Override protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putString("screen", screen.name());
        state.putBoolean("playing", playing);
        state.putBoolean("prompting", prompting);
        state.putBoolean("requested", vpnRequested);
        state.putLong("deadline", deadline);
        state.putInt("issue", issue);
        state.putString("update", updateTag);
    }

    @Override protected void onResume() {
        super.onResume();
        foreground = true;
        installed = game() != null;
        InstallResultReceiver.resumePending(this);
        handler.post(tick);
    }

    @Override protected void onPause() {
        foreground = false;
        handler.removeCallbacks(tick);
        super.onPause();
    }

    @Override public void onBackPressed() { goBack(); }

    private void go(Screen target) {
        screen = target;
        render();
    }

    private void goBack() {
        switch (screen) {
            case MAIN -> finish();
            case SETTINGS -> go(Screen.MAIN);
            case ACCOUNT, DISPLAY, DIAGNOSTICS -> go(Screen.SETTINGS);
            case LANGUAGE -> go(Screen.DISPLAY);
        }
    }

    private Palette palette() {
        String theme = ServerService.settings(this).getString("theme", Palette.THEME_DARK);
        if (Palette.THEME_LIGHT.equals(theme)) return Palette.LIGHT;
        if (!Palette.THEME_SYSTEM.equals(theme)) return Palette.DARK;
        int mode = getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK;
        return mode == Configuration.UI_MODE_NIGHT_YES ? Palette.DARK : Palette.LIGHT;
    }

    private void render() {
        palette = palette();
        widgets = new Widgets(this, palette);
        LinearLayout root = widgets.column();
        root.setBackgroundColor(palette.ground());
        int side = widgets.dp(20);
        root.setPadding(side, 0, side, 0);
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            root.setOnApplyWindowInsetsListener((view, insets) -> {
                var edges = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()
                    | WindowInsets.Type.ime());
                view.setPadding(side + edges.left, edges.top, side + edges.right, edges.bottom);
                return WindowInsets.CONSUMED;
            });
        }
        root.addView(widgets.topBar(getString(title()), screen == Screen.MAIN ? null : this::goBack,
            screen == Screen.MAIN ? () -> go(Screen.SETTINGS) : null, getString(R.string.back), getString(R.string.settings)));
        root.addView(widgets.divider());
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setClipToPadding(false);
        LinearLayout content = widgets.column();
        content.setPadding(0, widgets.dp(16), 0, widgets.dp(24));
        scroll.addView(content, new ScrollView.LayoutParams(MATCH, WRAP));
        root.addView(scroll, new LinearLayout.LayoutParams(MATCH, 0, 1));
        switch (screen) {
            case MAIN -> main(content);
            case SETTINGS -> settings(content);
            case ACCOUNT -> account(content);
            case DISPLAY -> display(content);
            case LANGUAGE -> language(content);
            case DIAGNOSTICS -> diagnostics(content);
        }
        setContentView(root);
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                int bars = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                controller.setSystemBarsAppearance(palette.dark() ? 0 : bars, bars);
            }
        } else {
            getWindow().setStatusBarColor(palette.ground());
            getWindow().setNavigationBarColor(palette.ground());
            getWindow().getDecorView().setSystemUiVisibility(palette.dark() ? 0
                : View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        }
    }

    private int title() {
        return switch (screen) {
            case MAIN -> R.string.app_name;
            case SETTINGS -> R.string.settings;
            case ACCOUNT -> R.string.account;
            case DISPLAY -> R.string.display;
            case LANGUAGE -> R.string.language;
            case DIAGNOSTICS -> R.string.diagnostics;
        };
    }

    private void main(LinearLayout content) {
        content.addView(new View(this), new LinearLayout.LayoutParams(MATCH, 0, 1));
        LinearLayout panel = widgets.column();
        int pad = widgets.dp(16);
        panel.setPadding(pad, pad, pad, pad);
        panel.setBackground(UiKit.rect(palette.band(), widgets.dp(12), 0, 0));
        LinearLayout row = new LinearLayout(this);
        row.setGravity(Gravity.CENTER_VERTICAL);
        dot = new View(this);
        dot.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        LinearLayout.LayoutParams dotParams = widgets.params(widgets.dp(8), widgets.dp(8));
        dotParams.setMarginEnd(widgets.dp(12));
        row.addView(dot, dotParams);
        status = widgets.headline("");
        status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        row.addView(status, new LinearLayout.LayoutParams(0, WRAP, 1));
        panel.addView(row);
        panel.addView(widgets.space(8));
        detail = widgets.text("", 12, palette.sub());
        panel.addView(detail);
        content.addView(panel, widgets.params(MATCH, WRAP));
        content.addView(new View(this), new LinearLayout.LayoutParams(MATCH, 0, 1));
        content.addView(widgets.space(24));
        play = addButton(content, UiKit.PRIMARY, R.string.play, this::togglePlay);
        addButton(content, UiKit.LINK, R.string.diagnostics, () -> go(Screen.DIAGNOSTICS));
        refreshVpnButton();
    }

    private void settings(LinearLayout content) {
        addButton(content, UiKit.TONAL, R.string.account, () -> go(Screen.ACCOUNT));
        addButton(content, UiKit.TONAL, R.string.display, () -> go(Screen.DISPLAY));
        addButton(content, UiKit.TONAL, R.string.diagnostics, () -> go(Screen.DIAGNOSTICS));
        section(content, R.string.about);
        content.addView(widgets.text(getString(R.string.version, BuildConfig.VERSION_NAME), 15, palette.ink()));
        addButton(content, UiKit.OUTLINE, R.string.check_update, this::checkUpdate);
    }

    private void account(LinearLayout content) {
        var prefs = ServerService.settings(this);
        EditText uid = field(content, R.string.sdk_uid, prefs.getString(ServerService.UID, ""));
        EditText commander = field(content, R.string.commander_id, prefs.getString(ServerService.COMMANDER, ""));
        TextView help = widgets.text(getString(R.string.account_help), 12, palette.sub());
        content.addView(help);
        addButton(content, UiKit.PRIMARY, R.string.save, () -> {
            String uidValue = uid.getText().toString().trim();
            String idValue = commander.getText().toString().trim();
            if (!(uidValue.isEmpty() && idValue.isEmpty()) && !validAccount(uidValue, idValue)) {
                commander.setError(getString(R.string.account_invalid));
                return;
            }
            prefs.edit().putString(ServerService.UID, uidValue).putString(ServerService.COMMANDER, idValue).apply();
            getSystemService(InputMethodManager.class).hideSoftInputFromWindow(commander.getWindowToken(), 0);
            goBack();
        });
    }

    private static boolean validAccount(String uid, String id) {
        if (!uid.matches("[0-9]{1,20}") || !id.matches("[0-9]{1,10}")) return false;
        long number = Long.parseLong(id);
        return number > 0 && number <= 0xffffffffL;
    }

    private EditText field(LinearLayout content, int label, String value) {
        TextView title = widgets.text(getString(label), 15, palette.ink());
        EditText field = new EditText(this);
        field.setId(View.generateViewId());
        field.setInputType(InputType.TYPE_CLASS_NUMBER);
        field.setSingleLine(true);
        field.setTextSize(15);
        field.setTextColor(palette.ink());
        field.setText(value);
        field.setContentDescription(getString(label));
        title.setLabelFor(field.getId());
        int pad = widgets.dp(12);
        field.setMinimumHeight(widgets.dp(48));
        field.setPadding(pad, pad, pad, pad);
        StateListDrawable border = new StateListDrawable();
        border.addState(new int[]{android.R.attr.state_focused},
            UiKit.rect(palette.band(), pad, palette.focus(), widgets.dp(2)));
        border.addState(new int[]{}, UiKit.rect(palette.band(), pad, palette.rule(), widgets.dp(1)));
        field.setBackground(border);
        content.addView(title);
        content.addView(widgets.space(4));
        content.addView(field, widgets.params(MATCH, WRAP));
        content.addView(widgets.space(16));
        return field;
    }

    private void display(LinearLayout content) {
        section(content, R.string.theme);
        option(content, "theme", Palette.THEME_DARK, Palette.THEME_DARK, R.string.theme_dark, false);
        option(content, "theme", Palette.THEME_LIGHT, Palette.THEME_DARK, R.string.theme_light, false);
        option(content, "theme", Palette.THEME_SYSTEM, Palette.THEME_DARK, R.string.use_system, false);
        section(content, R.string.language);
        addButton(content, UiKit.TONAL, R.string.language, () -> go(Screen.LANGUAGE));
    }

    private void language(LinearLayout content) {
        option(content, "language", "system", "system", R.string.use_system, true);
        option(content, "language", "ja", "system", R.string.language_ja, true);
        option(content, "language", "en", "system", R.string.language_en, true);
    }

    private void option(LinearLayout content, String key, String value, String fallback, int label, boolean recreate) {
        var prefs = ServerService.settings(this);
        boolean selected = value.equals(prefs.getString(key, fallback));
        Button button = addButton(content, selected ? UiKit.TONAL : UiKit.LINK, label, () -> {
            prefs.edit().putString(key, value).apply();
            if (recreate) recreate(); else render();
        });
        button.setSelected(selected);
        if (selected) button.setContentDescription(getString(R.string.selected, getString(label)));
    }

    private void diagnostics(LinearLayout content) {
        addButton(content, UiKit.TONAL, R.string.export_logs, this::saveLogs);
        addButton(content, UiKit.OUTLINE, R.string.log_tail, () -> IO.execute(() -> {
            try {
                String tail = LogExport.tail(this, 16 << 10);
                runOnUiThread(() -> {
                    if (!isFinishing() && !isDestroyed() && screen == Screen.DIAGNOSTICS) {
                        showDialog(R.string.log_tail, tail.isEmpty() ? getString(R.string.log_empty) : tail, 0, null);
                    }
                });
            } catch (Exception ex) {
                report("LOG", ex);
            }
        }));
    }

    private Button addButton(LinearLayout content, int style, int label, Runnable action) {
        content.addView(widgets.space(8));
        Button button = widgets.button(style, getString(label), action);
        content.addView(button, widgets.params(MATCH, WRAP));
        return button;
    }

    private void section(LinearLayout content, int label) {
        content.addView(widgets.space(16));
        TextView text = widgets.text(getString(label), 13, palette.sub());
        text.setTypeface(UiKit.display());
        text.setLetterSpacing(0.04f);
        text.setAccessibilityHeading(true);
        content.addView(text);
        content.addView(widgets.space(8));
    }

    private Intent game() {
        return getPackageManager().getLaunchIntentForPackage(GameVpnService.GAME);
    }

    private void togglePlay() {
        if (playing || ServerService.state != ProgressSteps.OFF || GameVpnService.state == ProgressSteps.UP) {
            stopPlay();
        } else if (game() != null) {
            issue = 0;
            GameVpnService.state = ProgressSteps.OFF;
            playing = true;
            deadline = SystemClock.elapsedRealtime() + PLAY_TIMEOUT_MS;
            AppEvents.record("Starting server");
            try {
                startForegroundService(new Intent(this, ServerService.class));
            } catch (RuntimeException ex) {
                failPlay("SERVER_START_TIMEOUT", ex);
            }
        }
        refreshVpnButton();
    }

    private void advancePlay() {
        if (!playing || prompting || !foreground) return;
        if (GameVpnService.state == ProgressSteps.BAD) {
            failPlay("VPN", null);
        } else if (SystemClock.elapsedRealtime() > deadline) {
            failPlay(vpnRequested ? "VPN" : "SERVER_START_TIMEOUT", null);
        } else if (ServerService.state == ProgressSteps.UP) {
            if (GameVpnService.state == ProgressSteps.UP) {
                Intent launch = game();
                if (launch == null) {
                    installed = false;
                    failPlay("LAUNCH", null);
                    return;
                }
                try {
                    playing = false;
                    vpnRequested = false;
                    startActivity(launch);
                    AppEvents.record("Game launched");
                } catch (RuntimeException ex) {
                    failPlay("LAUNCH", ex);
                }
            } else if (!vpnRequested) {
                try {
                    Intent permission = VpnService.prepare(this);
                    if (permission == null) startVpn();
                    else {
                        prompting = true;
                        startActivityForResult(permission, VPN_PERMISSION);
                    }
                } catch (RuntimeException ex) {
                    failPlay("VPN", ex);
                }
            }
        }
    }

    private void startVpn() {
        vpnRequested = true;
        deadline = SystemClock.elapsedRealtime() + 15_000;
        try {
            startForegroundService(new Intent(this, GameVpnService.class));
        } catch (RuntimeException ex) {
            failPlay("VPN", ex);
        }
    }

    private void stopPlay() {
        playing = prompting = vpnRequested = false;
        stopService(new Intent(this, GameVpnService.class));
        stopService(new Intent(this, ServerService.class));
        GameVpnService.state = ProgressSteps.OFF;
        issue = 0;
        AppEvents.record("Stopped");
    }

    private void failPlay(String code, Exception ex) {
        stopPlay();
        issue = ErrorHints.messageFor(code, ex == null ? null : ex.getMessage());
        AppEvents.record(code + (ex == null ? "" : ": " + ex));
        refreshVpnButton();
    }

    private void refreshVpnButton() {
        if (screen != Screen.MAIN || play == null) return;
        int server = ServerService.state;
        int vpn = GameVpnService.state;
        int current = issue != 0 || server == ProgressSteps.BAD || vpn == ProgressSteps.BAD ? ProgressSteps.BAD
            : server == ProgressSteps.UP && vpn == ProgressSteps.UP ? ProgressSteps.UP
            : playing || server != ProgressSteps.OFF || vpn == ProgressSteps.BOOT ? ProgressSteps.BOOT
            : ProgressSteps.OFF;
        int stateLabel = installed ? ProgressSteps.stringFor(current) : R.string.game_missing;
        if (!getString(stateLabel).contentEquals(status.getText())) status.setText(stateLabel);
        String description = issue != 0 ? getString(issue)
            : vpn == ProgressSteps.BAD ? getString(R.string.err_vpn)
            : installed ? getString(R.string.local_address, ServerService.ADDRESS) : getString(R.string.game_not_detected);
        if (!description.contentEquals(detail.getText())) detail.setText(description);
        int color = UiKit.stateColor(palette, installed ? current : ProgressSteps.OFF);
        if (!(dot.getTag() instanceof Integer active) || active != color) {
            GradientDrawable circle = new GradientDrawable();
            circle.setShape(GradientDrawable.OVAL);
            circle.setColor(color);
            dot.setBackground(circle);
            dot.setTag(color);
        }
        dot.setAlpha(current == ProgressSteps.BOOT && installed && UiKit.animationsEnabled(this)
            && (SystemClock.uptimeMillis() / 500) % 2 == 0 ? 0.45f : 1f);
        int action = playing && current != ProgressSteps.UP ? R.string.preparing
            : server != ProgressSteps.OFF || vpn == ProgressSteps.UP ? R.string.stop : R.string.play;
        CharSequence label = getString(action);
        if (!label.equals(play.getText())) UiKit.label(play, label);
        if (action == R.string.preparing) play.setContentDescription(getString(R.string.cancel_start));
        play.setEnabled(installed || playing || server != ProgressSteps.OFF || vpn == ProgressSteps.UP);
    }

    private void saveLogs() {
        Intent save = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType("application/zip").putExtra(Intent.EXTRA_TITLE, LogZip.fileName(new Date()));
        try {
            startActivityForResult(save, SAVE_LOGS);
        } catch (RuntimeException ex) {
            report("LOG", ex);
        }
    }

    private void checkUpdate() {
        if (updateBusy) return;
        updateBusy = true;
        Toast.makeText(this, R.string.checking_update, Toast.LENGTH_SHORT).show();
        IO.execute(() -> {
            try {
                String tag = AppUpdater.check(BuildConfig.UPDATE_REPOSITORY, BuildConfig.VERSION_NAME);
                runOnUiThread(() -> {
                    updateBusy = false;
                    if (isFinishing() || isDestroyed()) return;
                    if (tag == null) showDialog(R.string.check_update, getString(R.string.no_update), 0, null);
                    else showDialog(R.string.check_update, getString(R.string.update_available, tag),
                        R.string.install_update, () -> downloadUpdate(tag));
                });
            } catch (Exception ex) {
                runOnUiThread(() -> updateBusy = false);
                report("UPDATE", ex);
            }
        });
    }

    private void downloadUpdate(String tag) {
        if (!getPackageManager().canRequestPackageInstalls()) {
            updateTag = tag;
            Intent permission = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + getPackageName()));
            try {
                startActivityForResult(permission, INSTALL_PERMISSION);
            } catch (RuntimeException ex) {
                report("UPDATE", ex);
            }
            return;
        }
        if (updateBusy) return;
        updateBusy = true;
        Toast.makeText(this, R.string.downloading_update, Toast.LENGTH_SHORT).show();
        IO.execute(() -> {
            try {
                File apk = AppUpdater.download(this, BuildConfig.UPDATE_REPOSITORY, tag, (done, total) -> {});
                PendingIntent result = PendingIntent.getBroadcast(this, 0, new Intent(this, InstallResultReceiver.class),
                    PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_MUTABLE);
                try {
                    AppUpdater.install(this, apk, result);
                } finally {
                    apk.delete();
                }
            } catch (Exception ex) {
                report("UPDATE", ex);
            } finally {
                runOnUiThread(() -> updateBusy = false);
            }
        });
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == VPN_PERMISSION) {
            prompting = false;
            if (!playing) return;
            if (result == RESULT_OK) startVpn();
            else failPlay("VPN", null);
        } else if (request == SAVE_LOGS && result == RESULT_OK && data != null && data.getData() != null) {
            Uri destination = data.getData();
            IO.execute(() -> {
                try {
                    LogExport.write(this, destination);
                    runOnUiThread(() -> Toast.makeText(this, R.string.logs_saved, Toast.LENGTH_SHORT).show());
                } catch (Exception ex) {
                    report("LOG", ex);
                }
            });
        } else if (request == INSTALL_PERMISSION && updateTag != null) {
            String tag = updateTag;
            updateTag = null;
            if (getPackageManager().canRequestPackageInstalls()) downloadUpdate(tag);
        }
    }

    private void showDialog(int title, CharSequence body, int action, Runnable confirm) {
        AlertDialog.Builder dialog = new AlertDialog.Builder(this, palette.dark()
            ? android.R.style.Theme_Material_Dialog_Alert : android.R.style.Theme_Material_Light_Dialog_Alert);
        dialog.setTitle(title).setMessage(body);
        dialog.setPositiveButton(action == 0 ? R.string.close : action, (view, which) -> {
            if (confirm != null) confirm.run();
        });
        if (confirm != null) dialog.setNegativeButton(R.string.cancel, null);
        dialog.show();
    }

    private void report(String code, Exception error) {
        AppEvents.record(code + ": " + error);
        int label = ErrorHints.messageFor(code, error.getMessage());
        runOnUiThread(() -> Toast.makeText(this, label, Toast.LENGTH_LONG).show());
    }
}
