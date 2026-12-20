package com.lukagejak.horizon;

import android.app.Activity;
import android.app.AlertDialog;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.PopupWindow;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.MessageDigest;
import java.util.Locale;

/**
 * Lightweight online Mods tab overlay for Goatman Horizon Mobile.
 * Fetches the mod catalog over HTTPS so mods are not bundled inside the APK.
 */
final class GoatmanModsUI {
    private static final String MOD_INDEX_URL =
            "https://cziviani2-dev.github.io/goatman-horizon-mods/index.json";

    private static PopupWindow overlayWindow;

    private GoatmanModsUI() {}

    static void attach(Activity activity) {
        final View decor = activity.getWindow().getDecorView();
        decor.post(() -> showOverlay(activity, decor));
    }

    static void ensureVisible(Activity activity) {
        final View decor = activity.getWindow().getDecorView();
        decor.post(() -> showOverlay(activity, decor));
    }

    static void detach() {
        if (overlayWindow != null) {
            try {
                if (overlayWindow.isShowing()) {
                    overlayWindow.dismiss();
                }
            } catch (Exception ignored) {}
            overlayWindow = null;
        }
    }

    private static void showOverlay(Activity activity, View decor) {
        if (activity.isFinishing() || activity.isDestroyed()) return;
        if (decor.getWindowToken() == null) return;
        if (overlayWindow != null && overlayWindow.isShowing()) return;

        int padH = dp(activity, 16);
        int padV = dp(activity, 8);

        TextView modsBtn = new TextView(activity);
        modsBtn.setText("MODS");
        modsBtn.setTextColor(Color.WHITE);
        modsBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        modsBtn.setTypeface(Typeface.DEFAULT_BOLD);
        modsBtn.setPadding(padH, padV, padH, padV);

        GradientDrawable bg = new GradientDrawable();
        bg.setColor(Color.argb(235, 198, 40, 40));
        bg.setCornerRadius(dp(activity, 18));
        bg.setStroke(dp(activity, 2), Color.WHITE);
        modsBtn.setBackground(bg);
        modsBtn.setElevation(dp(activity, 10));
        modsBtn.setOnClickListener(v -> showModsDialog(activity));

        PopupWindow pw = new PopupWindow(
                modsBtn,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                false
        );
        pw.setBackgroundDrawable(null);
        pw.setOutsideTouchable(false);
        pw.setClippingEnabled(false);

        int topMargin = dp(activity, 12);
        int rightMargin = dp(activity, 16);
        if (android.os.Build.VERSION.SDK_INT >= 28) {
            android.view.WindowInsets wi = decor.getRootWindowInsets();
            if (wi != null && wi.getDisplayCutout() != null) {
                topMargin = Math.max(topMargin, wi.getDisplayCutout().getSafeInsetTop() + dp(activity, 8));
                rightMargin = Math.max(rightMargin, wi.getDisplayCutout().getSafeInsetRight() + dp(activity, 12));
            }
        }

        try {
            pw.showAtLocation(decor, Gravity.TOP | Gravity.END, rightMargin, topMargin);
            overlayWindow = pw;
        } catch (Exception ignored) {}
    }

    private static File modsDir(Activity activity) {
        File ext = activity.getExternalFilesDir(null);
        File base = ext != null ? ext : activity.getFilesDir();
        File dir = new File(base, "mods");
        if (!dir.exists()) {
            dir.mkdirs();
        }
        return dir;
    }

    private static void showModsDialog(Activity activity) {
        LinearLayout root = new LinearLayout(activity);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.parseColor("#14141A"));
        int p = dp(activity, 16);
        root.setPadding(p, p, p, p);

        TextView title = new TextView(activity);
        title.setText("Mods — Biblioteca Online");
        title.setTextColor(Color.WHITE);
        title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        root.addView(title);

        TextView subtitle = new TextView(activity);
        subtitle.setText("Baixe os mods direto da nuvem (precisa de internet).");
        subtitle.setTextColor(Color.parseColor("#AAAAAA"));
        subtitle.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        subtitle.setPadding(0, dp(activity, 2), 0, dp(activity, 8));
        root.addView(subtitle);

        // Offline account (nick) section backed by Horizon's horizon-player.txt
        root.addView(buildOfflineAccountCard(activity));

        ScrollView scroll = new ScrollView(activity);
        LinearLayout list = new LinearLayout(activity);
        list.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(list);

        LinearLayout.LayoutParams scrollLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                dp(activity, 240)
        );
        root.addView(scroll, scrollLp);

        TextView status = new TextView(activity);
        status.setText("Carregando catalogo online...");
        status.setTextColor(Color.parseColor("#CCCCCC"));
        status.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        status.setPadding(0, dp(activity, 12), 0, dp(activity, 12));
        list.addView(status);

        AlertDialog dialog = new AlertDialog.Builder(activity)
                .setView(root)
                .setPositiveButton("Fechar", null)
                .setNeutralButton("Atualizar", null)
                .create();

        dialog.setOnShowListener(d -> {
            Button refresh = dialog.getButton(AlertDialog.BUTTON_NEUTRAL);
            refresh.setOnClickListener(v -> loadCatalog(activity, list));
            loadCatalog(activity, list);
        });

        dialog.show();
    }

    private static View buildOfflineAccountCard(Activity activity) {
        LinearLayout card = new LinearLayout(activity);
        card.setOrientation(LinearLayout.VERTICAL);
        int p = dp(activity, 10);
        card.setPadding(p, p, p, p);

        GradientDrawable cardBg = new GradientDrawable();
        cardBg.setColor(Color.parseColor("#1A1A22"));
        cardBg.setCornerRadius(dp(activity, 10));
        cardBg.setStroke(dp(activity, 1), Color.parseColor("#353542"));
        card.setBackground(cardBg);

        LinearLayout.LayoutParams cardLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
        );
        cardLp.setMargins(0, 0, 0, dp(activity, 10));
        card.setLayoutParams(cardLp);

        TextView label = new TextView(activity);
        label.setText("Conta Offline (Singleplayer / LAN)");
        label.setTextColor(Color.WHITE);
        label.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        label.setTypeface(Typeface.DEFAULT_BOLD);
        card.addView(label);

        LinearLayout row = new LinearLayout(activity);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(activity, 6), 0, 0);

        EditText input = new EditText(activity);
        input.setSingleLine(true);
        input.setHint("Seu nick (3-16 letras/numeros)");
        input.setHintTextColor(Color.parseColor("#777788"));
        input.setTextColor(Color.WHITE);
        input.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        String current = readOfflineName(activity);
        if (!current.isEmpty()) {
            input.setText(current);
        }
        GradientDrawable inBg = new GradientDrawable();
        inBg.setColor(Color.parseColor("#101016"));
        inBg.setCornerRadius(dp(activity, 6));
        inBg.setStroke(dp(activity, 1), Color.parseColor("#444455"));
        input.setBackground(inBg);
        input.setPadding(dp(activity, 10), dp(activity, 6), dp(activity, 10), dp(activity, 6));

        LinearLayout.LayoutParams inLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f
        );
        inLp.setMargins(0, 0, dp(activity, 8), 0);
        row.addView(input, inLp);

        Button saveBtn = new Button(activity);
        saveBtn.setAllCaps(false);
        saveBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        saveBtn.setText("Salvar");
        styleButton(activity, saveBtn, "#2E7D32");
        saveBtn.setOnClickListener(v -> {
            String nick = input.getText().toString().trim();
            if (!isValidOfflineName(nick)) {
                Toast.makeText(activity,
                        "Nick invalido (use 1-16 letras, numeros ou _).",
                        Toast.LENGTH_SHORT).show();
                return;
            }
            if (writeOfflineName(activity, nick)) {
                Toast.makeText(activity,
                        "Nick offline salvo: " + nick + ". Reinicie o app para aplicar.",
                        Toast.LENGTH_LONG).show();
            } else {
                Toast.makeText(activity, "Erro ao salvar nick offline.", Toast.LENGTH_SHORT).show();
            }
        });
        row.addView(saveBtn);
        card.addView(row);

        TextView hint = new TextView(activity);
        hint.setText("Usado sem login Microsoft em mundos locais, LAN e servidores offline-mode.");
        hint.setTextColor(Color.parseColor("#888899"));
        hint.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10);
        hint.setPadding(0, dp(activity, 4), 0, 0);
        card.addView(hint);

        return card;
    }

    private static boolean isValidOfflineName(String name) {
        if (name == null || name.isEmpty() || name.length() > 16) return false;
        for (int i = 0; i < name.length(); i++) {
            char c = name.charAt(i);
            boolean ok = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')
                    || (c >= '0' && c <= '9') || c == '_';
            if (!ok) return false;
        }
        return true;
    }

    private static String readOfflineName(Activity activity) {
        File[] candidates = new File[] {
                new File(activity.getFilesDir(), "horizon-player.txt"),
                activity.getExternalFilesDir(null) != null
                        ? new File(activity.getExternalFilesDir(null), "horizon-player.txt") : null
        };
        for (File f : candidates) {
            if (f == null || !f.exists()) continue;
            try {
                String text = new String(Files.readAllBytes(f.toPath()), StandardCharsets.UTF_8);
                for (String line : text.split("\n")) {
                    String trimmed = line.replace("\r", "");
                    if (trimmed.startsWith("name:")) {
                        String val = trimmed.substring(5).trim();
                        if (isValidOfflineName(val)) return val;
                    }
                }
            } catch (Exception ignored) {}
        }
        return "";
    }

    private static boolean writeOfflineName(Activity activity, String name) {
        boolean anyOk = false;
        byte[] content = ("name:" + name + "\n").getBytes(StandardCharsets.UTF_8);
        File[] targets = new File[] {
                new File(activity.getFilesDir(), "horizon-player.txt"),
                activity.getExternalFilesDir(null) != null
                        ? new File(activity.getExternalFilesDir(null), "horizon-player.txt") : null
        };
        for (File f : targets) {
            if (f == null) continue;
            try {
                File parent = f.getParentFile();
                if (parent != null && !parent.exists()) parent.mkdirs();
                try (FileOutputStream fos = new FileOutputStream(f)) {
                    fos.write(content);
                }
                anyOk = true;
            } catch (Exception ignored) {}
        }
        return anyOk;
    }

    private static void loadCatalog(Activity activity, LinearLayout list) {
        list.removeAllViews();
        TextView loading = new TextView(activity);
        loading.setText("Buscando mods em cziviani2-dev.github.io...");
        loading.setTextColor(Color.parseColor("#CCCCCC"));
        loading.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        list.addView(loading);

        new Thread(() -> {
            try {
                byte[] data = httpGet(MOD_INDEX_URL);
                String jsonStr = new String(data, "UTF-8");
                JSONObject root = new JSONObject(jsonStr);
                JSONArray projects = root.getJSONArray("projects");

                activity.runOnUiThread(() -> {
                    list.removeAllViews();
                    if (projects.length() == 0) {
                        TextView empty = new TextView(activity);
                        empty.setText("Nenhum mod encontrado no catalogo.");
                        empty.setTextColor(Color.parseColor("#CCCCCC"));
                        list.addView(empty);
                        return;
                    }
                    for (int i = 0; i < projects.length(); i++) {
                        JSONObject proj = projects.optJSONObject(i);
                        if (proj != null) {
                            list.addView(buildModCard(activity, proj));
                        }
                    }
                });
            } catch (Exception e) {
                activity.runOnUiThread(() -> {
                    list.removeAllViews();
                    TextView err = new TextView(activity);
                    err.setText("Sem conexao ou erro ao carregar catalogo:\n" + e.getMessage());
                    err.setTextColor(Color.parseColor("#FF6B6B"));
                    err.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
                    list.addView(err);
                });
            }
        }).start();
    }

    private static View buildModCard(Activity activity, JSONObject proj) {
        String name = proj.optString("name", proj.optString("id", "Mod"));
        String summary = proj.optString("summary", "");
        JSONArray versions = proj.optJSONArray("versions");
        JSONObject latest = (versions != null && versions.length() > 0)
                ? versions.optJSONObject(0) : null;
        String version = latest != null ? latest.optString("version", "?") : "?";
        JSONObject fileObj = latest != null ? latest.optJSONObject("file") : null;
        String fileName = fileObj != null ? fileObj.optString("name", "") : "";
        String fileUrl = fileObj != null ? fileObj.optString("url", "") : "";
        long fileSize = fileObj != null ? fileObj.optLong("size", 0) : 0;
        String sha256 = fileObj != null ? fileObj.optString("sha256", "") : "";

        LinearLayout card = new LinearLayout(activity);
        card.setOrientation(LinearLayout.VERTICAL);
        int p = dp(activity, 12);
        card.setPadding(p, p, p, p);

        GradientDrawable cardBg = new GradientDrawable();
        cardBg.setColor(Color.parseColor("#1E1E26"));
        cardBg.setCornerRadius(dp(activity, 10));
        cardBg.setStroke(dp(activity, 1), Color.parseColor("#353542"));
        card.setBackground(cardBg);

        LinearLayout.LayoutParams cardLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
        );
        cardLp.setMargins(0, 0, 0, dp(activity, 10));
        card.setLayoutParams(cardLp);

        TextView nameTv = new TextView(activity);
        nameTv.setText(name + "  v" + version);
        nameTv.setTextColor(Color.WHITE);
        nameTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        nameTv.setTypeface(Typeface.DEFAULT_BOLD);
        card.addView(nameTv);

        if (!summary.isEmpty()) {
            TextView descTv = new TextView(activity);
            descTv.setText(summary);
            descTv.setTextColor(Color.parseColor("#BBBBCC"));
            descTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
            descTv.setPadding(0, dp(activity, 4), 0, dp(activity, 8));
            card.addView(descTv);
        }

        File target = new File(modsDir(activity), fileName);
        boolean installed = !fileName.isEmpty() && target.exists() && target.length() > 0;

        LinearLayout actions = new LinearLayout(activity);
        actions.setOrientation(LinearLayout.HORIZONTAL);
        actions.setGravity(Gravity.CENTER_VERTICAL);

        TextView metaTv = new TextView(activity);
        metaTv.setText(installed ? ("Instalado (" + formatSize(target.length()) + ")")
                : formatSize(fileSize));
        metaTv.setTextColor(installed ? Color.parseColor("#6EE7B7") : Color.parseColor("#9999AA"));
        metaTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        LinearLayout.LayoutParams metaLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f
        );
        actions.addView(metaTv, metaLp);

        Button actionBtn = new Button(activity);
        actionBtn.setAllCaps(false);
        actionBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        styleButton(activity, actionBtn, installed ? "#2E3440" : "#C62828");
        actionBtn.setText(installed ? "Remover" : "Baixar");

        actionBtn.setOnClickListener(v -> {
            if (target.exists() && target.length() > 0) {
                boolean ok = target.delete();
                metaTv.setText(ok ? formatSize(fileSize) : "Erro ao remover");
                metaTv.setTextColor(Color.parseColor("#9999AA"));
                actionBtn.setText("Baixar");
                styleButton(activity, actionBtn, "#C62828");
                return;
            }
            if (fileUrl.isEmpty() || fileName.isEmpty()) {
                Toast.makeText(activity, "Link invalido no catalogo.", Toast.LENGTH_SHORT).show();
                return;
            }
            actionBtn.setEnabled(false);
            actionBtn.setText("Baixando...");
            metaTv.setText("Conectando...");
            downloadMod(activity, fileUrl, target, sha256, metaTv, actionBtn, fileSize);
        });

        actions.addView(actionBtn);
        card.addView(actions);
        return card;
    }

    private static void downloadMod(
            Activity activity,
            String urlStr,
            File target,
            String expectedSha256,
            TextView metaTv,
            Button actionBtn,
            long expectedSize
    ) {
        new Thread(() -> {
            try {
                byte[] bytes = httpGet(urlStr);
                if (expectedSha256 != null && !expectedSha256.isEmpty()) {
                    String actual = sha256Hex(bytes);
                    if (!actual.equalsIgnoreCase(expectedSha256)) {
                        throw new SecurityException("SHA-256 invalido!");
                    }
                }
                File tmp = new File(target.getParentFile(), target.getName() + ".part");
                try (FileOutputStream fos = new FileOutputStream(tmp)) {
                    fos.write(bytes);
                }
                if (target.exists()) {
                    target.delete();
                }
                if (!tmp.renameTo(target)) {
                    throw new IllegalStateException("Nao foi possivel salvar o arquivo.");
                }
                // Also mirror into internal files/mods for engine paths that check internal storage.
                try {
                    File internalMods = new File(activity.getFilesDir(), "mods");
                    if (!internalMods.exists()) internalMods.mkdirs();
                    try (FileOutputStream fos = new FileOutputStream(new File(internalMods, target.getName()))) {
                        fos.write(bytes);
                    }
                } catch (Exception ignored) {}

                activity.runOnUiThread(() -> {
                    metaTv.setText("Instalado (" + formatSize(bytes.length) + ")");
                    metaTv.setTextColor(Color.parseColor("#6EE7B7"));
                    actionBtn.setText("Remover");
                    styleButton(activity, actionBtn, "#2E3440");
                    actionBtn.setEnabled(true);
                    Toast.makeText(activity, target.getName() + " baixado!", Toast.LENGTH_SHORT).show();
                });
            } catch (Exception e) {
                activity.runOnUiThread(() -> {
                    metaTv.setText("Erro: " + e.getMessage());
                    metaTv.setTextColor(Color.parseColor("#FF6B6B"));
                    actionBtn.setText("Baixar");
                    styleButton(activity, actionBtn, "#C62828");
                    actionBtn.setEnabled(true);
                });
            }
        }).start();
    }

    private static byte[] httpGet(String urlStr) throws Exception {
        String current = urlStr;
        for (int hop = 0; hop < 6; hop++) {
            HttpURLConnection conn = (HttpURLConnection) new URL(current).openConnection();
            conn.setInstanceFollowRedirects(true);
            conn.setConnectTimeout(15000);
            conn.setReadTimeout(30000);
            conn.setRequestProperty("User-Agent", "GoatmanHorizonMobile/0.2");
            int code = conn.getResponseCode();
            if (code == HttpURLConnection.HTTP_MOVED_TEMP
                    || code == HttpURLConnection.HTTP_MOVED_PERM
                    || code == HttpURLConnection.HTTP_SEE_OTHER
                    || code == 307 || code == 308) {
                String next = conn.getHeaderField("Location");
                conn.disconnect();
                if (next == null || next.isEmpty()) throw new IllegalStateException("Redirect vazio");
                current = next;
                continue;
            }
            if (code < 200 || code >= 300) {
                conn.disconnect();
                throw new IllegalStateException("HTTP " + code);
            }
            try (InputStream in = conn.getInputStream();
                 ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                byte[] buf = new byte[8192];
                int n;
                while ((n = in.read(buf)) >= 0) {
                    out.write(buf, 0, n);
                }
                return out.toByteArray();
            } finally {
                conn.disconnect();
            }
        }
        throw new IllegalStateException("Muitos redirecionamentos");
    }

    private static String sha256Hex(byte[] data) throws Exception {
        MessageDigest md = MessageDigest.getInstance("SHA-256");
        byte[] digest = md.digest(data);
        StringBuilder sb = new StringBuilder(digest.length * 2);
        for (byte b : digest) {
            sb.append(String.format(Locale.ROOT, "%02x", b));
        }
        return sb.toString();
    }

    private static String formatSize(long bytes) {
        if (bytes >= 1024L * 1024L) {
            return String.format(Locale.ROOT, "%.1f MB", bytes / (1024.0 * 1024.0));
        }
        if (bytes >= 1024L) {
            return String.format(Locale.ROOT, "%.0f KB", bytes / 1024.0);
        }
        return bytes + " B";
    }

    private static void styleButton(Activity activity, Button btn, String colorHex) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(Color.parseColor(colorHex));
        d.setCornerRadius(dp(activity, 8));
        btn.setBackground(d);
        btn.setTextColor(Color.WHITE);
        btn.setPadding(dp(activity, 14), dp(activity, 6), dp(activity, 14), dp(activity, 6));
    }

    private static int dp(Activity activity, int value) {
        return Math.round(TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP,
                value,
                activity.getResources().getDisplayMetrics()
        ));
    }
}
