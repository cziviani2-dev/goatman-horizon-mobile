package com.lukagejak.horizon;

import android.app.Activity;
import android.app.Dialog;
import android.content.res.ColorStateList;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.text.Editable;
import android.text.TextUtils;
import android.text.TextWatcher;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.PopupWindow;
import android.widget.ProgressBar;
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
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Fullscreen TLauncher-style online Mods browser for Goatman Horizon Mobile.
 * Uses only standard Android SDK widgets (no extra Gradle dependencies).
 * Fetches the live catalog from GitHub Pages so mods stay outside the APK.
 */
final class GoatmanModsUI {
    private static final String MOD_INDEX_URL =
            "https://cziviani2-dev.github.io/goatman-horizon-mods/index.json";

    private static final int TAB_ALL = 0;
    private static final int TAB_INSTALLED = 1;
    private static final int TAB_OFFLINE = 2;

    // Palette (dark TLauncher-style + Goatman crimson accent)
    private static final int C_BG = Color.parseColor("#0D0F14");
    private static final int C_SURFACE = Color.parseColor("#141821");
    private static final int C_CARD = Color.parseColor("#1A1F2B");
    private static final int C_CARD_BORDER = Color.parseColor("#2A3142");
    private static final int C_CARD_INSTALLED = Color.parseColor("#23533A");
    private static final int C_INPUT = Color.parseColor("#0F1219");
    private static final int C_ACCENT = Color.parseColor("#E53935");
    private static final int C_ACCENT_DARK = Color.parseColor("#B71C1C");
    private static final int C_GREEN = Color.parseColor("#2E7D32");
    private static final int C_GREEN_TEXT = Color.parseColor("#6EE7B7");
    private static final int C_SLATE_BTN = Color.parseColor("#2B3242");
    private static final int C_TEXT = Color.parseColor("#F3F4F6");
    private static final int C_TEXT_MUTED = Color.parseColor("#9CA3AF");
    private static final int C_TEXT_DIM = Color.parseColor("#6B7280");
    private static final int C_DIVIDER = Color.parseColor("#232836");

    private static PopupWindow overlayWindow;
    private static Dialog activeDialog;

    private static final List<JSONObject> cachedProjects = new ArrayList<JSONObject>();
    private static final Map<String, Bitmap> iconCache = new HashMap<String, Bitmap>();
    private static final Set<String> downloadingFiles = new HashSet<String>();
    private static final Map<String, Integer> downloadProgress = new HashMap<String, Integer>();

    private static boolean catalogLoaded = false;
    private static boolean catalogLoading = false;
    private static String catalogError = null;

    private GoatmanModsUI() {}

    static void attach(Activity activity) {
        final View decor = activity.getWindow().getDecorView();
        decor.post(new Runnable() {
            @Override
            public void run() {
                showOverlay(activity, decor);
            }
        });
    }

    static void ensureVisible(Activity activity) {
        if (activeDialog != null && activeDialog.isShowing()) {
            return;
        }
        final View decor = activity.getWindow().getDecorView();
        decor.post(new Runnable() {
            @Override
            public void run() {
                showOverlay(activity, decor);
            }
        });
    }

    static void detach() {
        dismissDialog();
        dismissOverlay();
    }

    private static void dismissOverlay() {
        if (overlayWindow != null) {
            try {
                if (overlayWindow.isShowing()) {
                    overlayWindow.dismiss();
                }
            } catch (Exception ignored) {}
            overlayWindow = null;
        }
    }

    private static void dismissDialog() {
        if (activeDialog != null) {
            try {
                if (activeDialog.isShowing()) {
                    activeDialog.dismiss();
                }
            } catch (Exception ignored) {}
            activeDialog = null;
        }
    }

    private static void showOverlay(final Activity activity, View decor) {
        if (activity.isFinishing() || activity.isDestroyed()) return;
        if (decor.getWindowToken() == null) return;
        if (activeDialog != null && activeDialog.isShowing()) return;
        if (overlayWindow != null && overlayWindow.isShowing()) return;

        int padH = dp(activity, 16);
        int padV = dp(activity, 8);

        TextView modsBtn = new TextView(activity);
        modsBtn.setText("MODS");
        modsBtn.setTextColor(Color.WHITE);
        modsBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        modsBtn.setTypeface(Typeface.DEFAULT_BOLD);
        modsBtn.setPadding(padH, padV, padH, padV);
        modsBtn.setBackground(roundRect(activity, C_ACCENT, 18, Color.WHITE, 2));
        modsBtn.setElevation(dp(activity, 10));
        modsBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                showModsBrowser(activity);
            }
        });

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
        if (Build.VERSION.SDK_INT >= 28) {
            WindowInsets wi = decor.getRootWindowInsets();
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

    private static final class BrowserState {
        final Activity activity;
        final Dialog dialog;
        final LinearLayout listContainer;
        final TextView tabAllBtn;
        final TextView tabInstalledBtn;
        final TextView tabOfflineBtn;
        final TextView headerSubtitle;
        final TextView sidebarFooter;
        final TextView refreshBtn;
        final EditText searchInput;
        int currentTab = TAB_ALL;
        String searchQuery = "";

        BrowserState(
                Activity activity,
                Dialog dialog,
                LinearLayout listContainer,
                TextView tabAllBtn,
                TextView tabInstalledBtn,
                TextView tabOfflineBtn,
                TextView headerSubtitle,
                TextView sidebarFooter,
                TextView refreshBtn,
                EditText searchInput
        ) {
            this.activity = activity;
            this.dialog = dialog;
            this.listContainer = listContainer;
            this.tabAllBtn = tabAllBtn;
            this.tabInstalledBtn = tabInstalledBtn;
            this.tabOfflineBtn = tabOfflineBtn;
            this.headerSubtitle = headerSubtitle;
            this.sidebarFooter = sidebarFooter;
            this.refreshBtn = refreshBtn;
            this.searchInput = searchInput;
        }

        boolean isAlive() {
            return !activity.isFinishing() && !activity.isDestroyed() && dialog.isShowing();
        }
    }

    private static void showModsBrowser(final Activity activity) {
        if (activity.isFinishing() || activity.isDestroyed()) return;
        dismissDialog();
        dismissOverlay();

        final Dialog dialog = new Dialog(activity, android.R.style.Theme_Black_NoTitleBar_Fullscreen);
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);

        // Compute safe inset margins so notches/cameras never clip controls
        int safeL = 0, safeT = 0, safeR = 0, safeB = 0;
        if (Build.VERSION.SDK_INT >= 28) {
            WindowInsets wi = activity.getWindow().getDecorView().getRootWindowInsets();
            if (wi != null && wi.getDisplayCutout() != null) {
                safeL = wi.getDisplayCutout().getSafeInsetLeft();
                safeT = wi.getDisplayCutout().getSafeInsetTop();
                safeR = wi.getDisplayCutout().getSafeInsetRight();
                safeB = wi.getDisplayCutout().getSafeInsetBottom();
            }
        }

        LinearLayout root = new LinearLayout(activity);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(C_BG);
        root.setPadding(safeL, safeT, safeR, safeB);

        // ==================== TOP HEADER BAR ====================
        LinearLayout header = new LinearLayout(activity);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        header.setBackgroundColor(C_SURFACE);
        header.setPadding(dp(activity, 18), dp(activity, 10), dp(activity, 14), dp(activity, 10));

        TextView brandPill = new TextView(activity);
        brandPill.setText("GH");
        brandPill.setTextColor(Color.WHITE);
        brandPill.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        brandPill.setTypeface(Typeface.DEFAULT_BOLD);
        brandPill.setGravity(Gravity.CENTER);
        brandPill.setBackground(roundRect(activity, C_ACCENT, 8, 0, 0));
        LinearLayout.LayoutParams brandLp = new LinearLayout.LayoutParams(dp(activity, 32), dp(activity, 32));
        brandLp.setMargins(0, 0, dp(activity, 10), 0);
        header.addView(brandPill, brandLp);

        LinearLayout titleCol = new LinearLayout(activity);
        titleCol.setOrientation(LinearLayout.VERTICAL);

        TextView titleTv = new TextView(activity);
        titleTv.setText("Goatman Horizon  ·  Central de Mods");
        titleTv.setTextColor(C_TEXT);
        titleTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16);
        titleTv.setTypeface(Typeface.DEFAULT_BOLD);
        titleCol.addView(titleTv);

        TextView headerSubtitle = new TextView(activity);
        headerSubtitle.setText("Catálogo online • Baixe e gerencie mods sem pesar no APK");
        headerSubtitle.setTextColor(C_TEXT_MUTED);
        headerSubtitle.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        titleCol.addView(headerSubtitle);

        LinearLayout.LayoutParams titleColLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f
        );
        header.addView(titleCol, titleColLp);

        TextView refreshBtn = new TextView(activity);
        refreshBtn.setText("↻  Atualizar");
        refreshBtn.setTextColor(C_TEXT);
        refreshBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        refreshBtn.setTypeface(Typeface.DEFAULT_BOLD);
        refreshBtn.setPadding(dp(activity, 14), dp(activity, 8), dp(activity, 14), dp(activity, 8));
        refreshBtn.setBackground(roundRect(activity, C_SLATE_BTN, 8, C_CARD_BORDER, 1));
        LinearLayout.LayoutParams refLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        refLp.setMargins(0, 0, dp(activity, 8), 0);
        header.addView(refreshBtn, refLp);

        TextView closeBtn = new TextView(activity);
        closeBtn.setText("✕  Fechar");
        closeBtn.setTextColor(Color.WHITE);
        closeBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        closeBtn.setTypeface(Typeface.DEFAULT_BOLD);
        closeBtn.setPadding(dp(activity, 14), dp(activity, 8), dp(activity, 14), dp(activity, 8));
        closeBtn.setBackground(roundRect(activity, C_ACCENT, 8, 0, 0));
        closeBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                dialog.dismiss();
            }
        });
        header.addView(closeBtn);

        root.addView(header, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        // Divider line below header
        View topDivider = new View(activity);
        topDivider.setBackgroundColor(C_DIVIDER);
        root.addView(topDivider, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(activity, 1)
        ));

        // ==================== TWO-COLUMN BODY ====================
        LinearLayout body = new LinearLayout(activity);
        body.setOrientation(LinearLayout.HORIZONTAL);
        root.addView(body, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        // -------- LEFT SIDEBAR (TLauncher-style navigation) --------
        LinearLayout sidebar = new LinearLayout(activity);
        sidebar.setOrientation(LinearLayout.VERTICAL);
        sidebar.setBackgroundColor(C_SURFACE);
        sidebar.setPadding(dp(activity, 12), dp(activity, 12), dp(activity, 12), dp(activity, 12));

        // Search input
        EditText searchInput = new EditText(activity);
        searchInput.setSingleLine(true);
        searchInput.setHint("Buscar mod...");
        searchInput.setHintTextColor(C_TEXT_DIM);
        searchInput.setTextColor(C_TEXT);
        searchInput.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        searchInput.setPadding(dp(activity, 10), dp(activity, 8), dp(activity, 10), dp(activity, 8));
        searchInput.setBackground(roundRect(activity, C_INPUT, 8, C_CARD_BORDER, 1));
        LinearLayout.LayoutParams searchLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        searchLp.setMargins(0, 0, 0, dp(activity, 12));
        sidebar.addView(searchInput, searchLp);

        TextView navHeader = new TextView(activity);
        navHeader.setText("CATEGORIAS");
        navHeader.setTextColor(C_TEXT_DIM);
        navHeader.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10);
        navHeader.setTypeface(Typeface.DEFAULT_BOLD);
        navHeader.setPadding(dp(activity, 6), 0, 0, dp(activity, 6));
        sidebar.addView(navHeader);

        TextView tabAllBtn = createSidebarTab(activity, "Todos os Mods");
        TextView tabInstalledBtn = createSidebarTab(activity, "Instalados");
        TextView tabOfflineBtn = createSidebarTab(activity, "Conta Offline");

        sidebar.addView(tabAllBtn, tabLayoutParams(activity));
        sidebar.addView(tabInstalledBtn, tabLayoutParams(activity));
        sidebar.addView(tabOfflineBtn, tabLayoutParams(activity));

        // Spacer pushes footer to bottom
        View spacer = new View(activity);
        sidebar.addView(spacer, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        View sideFootDiv = new View(activity);
        sideFootDiv.setBackgroundColor(C_DIVIDER);
        LinearLayout.LayoutParams sfDivLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(activity, 1)
        );
        sfDivLp.setMargins(0, dp(activity, 8), 0, dp(activity, 8));
        sidebar.addView(sideFootDiv, sfDivLp);

        TextView sidebarFooter = new TextView(activity);
        sidebarFooter.setText("cziviani2-dev.github.io\n0 mods instalados");
        sidebarFooter.setTextColor(C_TEXT_DIM);
        sidebarFooter.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10);
        sidebarFooter.setLineSpacing(dp(activity, 2), 1f);
        sidebar.addView(sidebarFooter);

        int sidebarWidth = dp(activity, 195);
        body.addView(sidebar, new LinearLayout.LayoutParams(
                sidebarWidth, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // Vertical divider between sidebar and main content
        View sideDivider = new View(activity);
        sideDivider.setBackgroundColor(C_DIVIDER);
        body.addView(sideDivider, new LinearLayout.LayoutParams(
                dp(activity, 1), ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // -------- RIGHT MAIN CONTENT PANEL --------
        ScrollView scroll = new ScrollView(activity);
        scroll.setFillViewport(true);
        scroll.setBackgroundColor(C_BG);

        LinearLayout listContainer = new LinearLayout(activity);
        listContainer.setOrientation(LinearLayout.VERTICAL);
        listContainer.setPadding(dp(activity, 16), dp(activity, 14), dp(activity, 16), dp(activity, 20));
        scroll.addView(listContainer, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        body.addView(scroll, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.MATCH_PARENT, 1f
        ));

        final BrowserState state = new BrowserState(
                activity, dialog, listContainer,
                tabAllBtn, tabInstalledBtn, tabOfflineBtn,
                headerSubtitle, sidebarFooter, refreshBtn, searchInput
        );

        tabAllBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                state.currentTab = TAB_ALL;
                renderBrowser(state);
            }
        });
        tabInstalledBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                state.currentTab = TAB_INSTALLED;
                renderBrowser(state);
            }
        });
        tabOfflineBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                state.currentTab = TAB_OFFLINE;
                renderBrowser(state);
            }
        });
        refreshBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                fetchCatalog(state, true);
            }
        });
        searchInput.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                state.searchQuery = s == null ? "" : s.toString().trim().toLowerCase(Locale.ROOT);
                if (state.currentTab == TAB_OFFLINE && !state.searchQuery.isEmpty()) {
                    state.currentTab = TAB_ALL;
                }
                renderBrowser(state);
            }

            @Override
            public void afterTextChanged(Editable s) {}
        });

        dialog.setContentView(root);
        dialog.setOnDismissListener(new android.content.DialogInterface.OnDismissListener() {
            @Override
            public void onDismiss(android.content.DialogInterface d) {
                if (activeDialog == dialog) {
                    activeDialog = null;
                }
                ensureVisible(activity);
            }
        });

        dialog.show();
        activeDialog = dialog;

        // Enforce edge-to-edge fullscreen immersive mode on the dialog window
        Window w = dialog.getWindow();
        if (w != null) {
            w.setLayout(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
            w.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_PAN);
            if (Build.VERSION.SDK_INT >= 30) {
                WindowInsetsController ic = w.getInsetsController();
                if (ic != null) {
                    ic.hide(WindowInsets.Type.systemBars());
                    ic.setSystemBarsBehavior(
                            WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                    );
                }
            } else {
                w.getDecorView().setSystemUiVisibility(
                        View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                                | View.SYSTEM_UI_FLAG_FULLSCREEN
                                | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                );
            }
        }

        renderBrowser(state);
        if (!catalogLoaded && !catalogLoading) {
            fetchCatalog(state, false);
        }
    }

    private static TextView createSidebarTab(Activity activity, String text) {
        TextView tv = new TextView(activity);
        tv.setText(text);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setPadding(dp(activity, 12), dp(activity, 10), dp(activity, 12), dp(activity, 10));
        return tv;
    }

    private static LinearLayout.LayoutParams tabLayoutParams(Activity activity) {
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        lp.setMargins(0, 0, 0, dp(activity, 6));
        return lp;
    }

    private static void updateSidebarStyles(BrowserState state) {
        int installedCount = countInstalledFiles(state.activity);
        int totalCount = cachedProjects.size();

        state.tabAllBtn.setText(totalCount > 0
                ? ("Todos os Mods  (" + totalCount + ")") : "Todos os Mods");
        state.tabInstalledBtn.setText("Instalados  (" + installedCount + ")");

        styleSidebarTab(state.activity, state.tabAllBtn, state.currentTab == TAB_ALL);
        styleSidebarTab(state.activity, state.tabInstalledBtn, state.currentTab == TAB_INSTALLED);
        styleSidebarTab(state.activity, state.tabOfflineBtn, state.currentTab == TAB_OFFLINE);

        String nick = readOfflineName(state.activity);
        String nickLine = nick.isEmpty() ? "Nick: padrao" : ("Nick: " + nick);
        state.sidebarFooter.setText(
                nickLine + "\n" + installedCount + " mod(s) instalado(s)\ncziviani2-dev.github.io"
        );
    }

    private static void styleSidebarTab(Activity activity, TextView tv, boolean active) {
        if (active) {
            tv.setTextColor(Color.WHITE);
            tv.setBackground(roundRect(activity, C_ACCENT_DARK, 8, C_ACCENT, 1));
        } else {
            tv.setTextColor(C_TEXT_MUTED);
            tv.setBackground(roundRect(activity, Color.TRANSPARENT, 8, 0, 0));
        }
    }

    private static void renderBrowser(BrowserState state) {
        if (!state.isAlive()) return;
        updateSidebarStyles(state);
        state.listContainer.removeAllViews();

        if (state.currentTab == TAB_OFFLINE) {
            state.headerSubtitle.setText("Conta Offline • Nick usado em singleplayer, LAN e servidores offline-mode");
            state.listContainer.addView(buildOfflineAccountPanel(state));
            return;
        }

        state.headerSubtitle.setText(state.currentTab == TAB_INSTALLED
                ? "Mods instalados localmente em /mods"
                : "Catálogo online • Baixe e gerencie mods sem pesar no APK");

        if (catalogLoading && cachedProjects.isEmpty()) {
            state.listContainer.addView(buildMessageCard(
                    state.activity,
                    "Carregando catálogo online...",
                    "Conectando em https://cziviani2-dev.github.io/goatman-horizon-mods/index.json",
                    C_TEXT_MUTED,
                    null,
                    null
            ));
            return;
        }

        if (catalogError != null && cachedProjects.isEmpty()) {
            final BrowserState st = state;
            state.listContainer.addView(buildMessageCard(
                    state.activity,
                    "Não foi possível carregar o catálogo online",
                    "Verifique sua internet e tente novamente.\nDetalhes: " + catalogError,
                    Color.parseColor("#FF8A80"),
                    "Tentar novamente",
                    new View.OnClickListener() {
                        @Override
                        public void onClick(View v) {
                            fetchCatalog(st, true);
                        }
                    }
            ));
            return;
        }

        // Section banner inside main panel
        TextView sectionTitle = new TextView(state.activity);
        sectionTitle.setText(state.currentTab == TAB_INSTALLED
                ? "MODS INSTALADOS" : "DISPONÍVEIS PARA DOWNLOAD");
        sectionTitle.setTextColor(C_TEXT_DIM);
        sectionTitle.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        sectionTitle.setTypeface(Typeface.DEFAULT_BOLD);
        sectionTitle.setPadding(dp(state.activity, 2), 0, 0, dp(state.activity, 10));
        state.listContainer.addView(sectionTitle);

        int shown = 0;
        for (int i = 0; i < cachedProjects.size(); i++) {
            JSONObject proj = cachedProjects.get(i);
            String modId = proj.optString("id", "mod");
            boolean installed = isFileInstalled(state.activity, modId + ".hmod");

            if (state.currentTab == TAB_INSTALLED && !installed) {
                continue;
            }
            if (!matchesSearch(proj, state.searchQuery)) {
                continue;
            }
            state.listContainer.addView(buildModCard(state, proj));
            shown++;
        }

        if (shown == 0) {
            String title = state.currentTab == TAB_INSTALLED
                    ? "Nenhum mod instalado ainda"
                    : "Nenhum mod encontrado";
            String desc = state.currentTab == TAB_INSTALLED
                    ? "Volte para 'Todos os Mods' e clique em BAIXAR nos mods que quiser jogar."
                    : "Tente limpar a busca ou tocar em Atualizar.";
            state.listContainer.addView(buildMessageCard(
                    state.activity, title, desc, C_TEXT_MUTED, null, null
            ));
        }
    }

    private static View buildMessageCard(
            Activity activity,
            String title,
            String desc,
            int titleColor,
            String btnText,
            View.OnClickListener onClick
    ) {
        LinearLayout card = new LinearLayout(activity);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setGravity(Gravity.CENTER_HORIZONTAL);
        int p = dp(activity, 24);
        card.setPadding(p, p, p, p);
        card.setBackground(roundRect(activity, C_CARD, 12, C_CARD_BORDER, 1));

        TextView t = new TextView(activity);
        t.setText(title);
        t.setTextColor(titleColor);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setGravity(Gravity.CENTER);
        card.addView(t);

        TextView d = new TextView(activity);
        d.setText(desc);
        d.setTextColor(C_TEXT_MUTED);
        d.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        d.setGravity(Gravity.CENTER);
        d.setPadding(0, dp(activity, 6), 0, btnText != null ? dp(activity, 14) : 0);
        card.addView(d);

        if (btnText != null && onClick != null) {
            Button b = new Button(activity);
            b.setAllCaps(false);
            b.setText(btnText);
            b.setTextColor(Color.WHITE);
            b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
            b.setTypeface(Typeface.DEFAULT_BOLD);
            b.setBackground(roundRect(activity, C_ACCENT, 8, 0, 0));
            b.setPadding(dp(activity, 18), dp(activity, 8), dp(activity, 18), dp(activity, 8));
            b.setOnClickListener(onClick);
            card.addView(b);
        }
        return card;
    }

    private static View buildModCard(final BrowserState state, final JSONObject proj) {
        final Activity activity = state.activity;
        final String modId = proj.optString("id", "mod");
        final String name = proj.optString("name", modId);
        final String summary = proj.optString("summary", "");
        final String iconUrl = proj.optString("icon", "");
        final String version = getVersion(proj);
        final String fileName = getFileName(proj);
        final String fileUrl = getFileUrl(proj);
        final long fileSize = getFileSize(proj);
        final String sha256 = getFileSha256(proj);
        final String author = getFirstAuthor(proj);
        final String category = getFirstCategory(proj);

        final File target = new File(modsDir(activity), modId + ".hmod");
        final boolean installed = !fileName.isEmpty() && target.exists() && target.length() > 0;
        final boolean isDownloading = downloadingFiles.contains(fileName);
        final int progressVal = downloadProgress.containsKey(fileName)
                ? downloadProgress.get(fileName) : 0;

        LinearLayout card = new LinearLayout(activity);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(activity, 14), dp(activity, 12), dp(activity, 14), dp(activity, 12));
        card.setBackground(roundRect(
                activity,
                C_CARD,
                12,
                installed ? C_CARD_INSTALLED : C_CARD_BORDER,
                installed ? 2 : 1
        ));

        LinearLayout.LayoutParams cardLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        cardLp.setMargins(0, 0, 0, dp(activity, 12));
        card.setLayoutParams(cardLp);

        LinearLayout topRow = new LinearLayout(activity);
        topRow.setOrientation(LinearLayout.HORIZONTAL);
        topRow.setGravity(Gravity.CENTER_VERTICAL);

        // ---- ICON SLOT (64x64dp, online PNG or crisp monogram fallback) ----
        final LinearLayout iconFrame = new LinearLayout(activity);
        iconFrame.setGravity(Gravity.CENTER);
        int iconBgColor = modId.contains("weapon")
                ? Color.parseColor("#2A3447") : Color.parseColor("#3B171B");
        iconFrame.setBackground(roundRect(activity, iconBgColor, 10, C_CARD_BORDER, 1));
        int iconPx = dp(activity, 64);
        LinearLayout.LayoutParams iconLp = new LinearLayout.LayoutParams(iconPx, iconPx);
        iconLp.setMargins(0, 0, dp(activity, 14), 0);

        Bitmap cachedBmp = iconUrl.isEmpty() ? null : iconCache.get(iconUrl);
        if (cachedBmp != null) {
            ImageView iv = new ImageView(activity);
            iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
            iv.setImageBitmap(cachedBmp);
            iconFrame.addView(iv, new LinearLayout.LayoutParams(iconPx - dp(activity, 4), iconPx - dp(activity, 4)));
        } else {
            TextView mono = new TextView(activity);
            mono.setText(monogram(name));
            mono.setTextColor(Color.WHITE);
            mono.setTextSize(TypedValue.COMPLEX_UNIT_SP, 20);
            mono.setTypeface(Typeface.DEFAULT_BOLD);
            mono.setGravity(Gravity.CENTER);
            iconFrame.addView(mono);
            if (!iconUrl.isEmpty()) {
                fetchIconAsync(state, iconUrl, iconFrame, iconPx);
            }
        }
        topRow.addView(iconFrame, iconLp);

        // ---- MIDDLE INFO COLUMN ----
        LinearLayout info = new LinearLayout(activity);
        info.setOrientation(LinearLayout.VERTICAL);

        LinearLayout titleRow = new LinearLayout(activity);
        titleRow.setOrientation(LinearLayout.HORIZONTAL);
        titleRow.setGravity(Gravity.CENTER_VERTICAL);

        TextView nameTv = new TextView(activity);
        nameTv.setText(name);
        nameTv.setTextColor(C_TEXT);
        nameTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        nameTv.setTypeface(Typeface.DEFAULT_BOLD);
        nameTv.setSingleLine(true);
        nameTv.setEllipsize(TextUtils.TruncateAt.END);
        titleRow.addView(nameTv, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        titleRow.addView(createBadge(activity, "v" + version, "#2A3142", "#D1D5DB"));
        if (!category.isEmpty()) {
            titleRow.addView(createBadge(
                    activity,
                    category.toUpperCase(Locale.ROOT),
                    category.equalsIgnoreCase("horror") ? "#4A1C21" : "#1F3647",
                    category.equalsIgnoreCase("horror") ? "#FCA5A5" : "#93C5FD"
            ));
        }
        if (installed) {
            titleRow.addView(createBadge(activity, "✓ INSTALADO", "#173D2B", "#6EE7B7"));
        }
        info.addView(titleRow);

        if (!summary.isEmpty()) {
            TextView descTv = new TextView(activity);
            descTv.setText(summary);
            descTv.setTextColor(C_TEXT_MUTED);
            descTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
            descTv.setMaxLines(2);
            descTv.setEllipsize(TextUtils.TruncateAt.END);
            descTv.setPadding(0, dp(activity, 4), 0, dp(activity, 5));
            info.addView(descTv);
        }

        // Metadata line: author · size · tags
        StringBuilder meta = new StringBuilder();
        if (!author.isEmpty()) {
            meta.append("Por ").append(author);
        }
        if (meta.length() > 0) meta.append("  •  ");
        meta.append(installed ? formatSize(target.length()) : formatSize(fileSize));
        String tags = getTagsLine(proj);
        if (!tags.isEmpty()) {
            meta.append("  •  ").append(tags);
        }
        TextView metaTv = new TextView(activity);
        metaTv.setText(meta.toString());
        metaTv.setTextColor(installed ? C_GREEN_TEXT : C_TEXT_DIM);
        metaTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        metaTv.setSingleLine(true);
        metaTv.setEllipsize(TextUtils.TruncateAt.END);
        info.addView(metaTv);

        LinearLayout.LayoutParams infoLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f
        );
        infoLp.setMargins(0, 0, dp(activity, 12), 0);
        topRow.addView(info, infoLp);

        // ---- RIGHT ACTION BUTTON ----
        final Button actionBtn = new Button(activity);
        actionBtn.setAllCaps(false);
        actionBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        actionBtn.setTypeface(Typeface.DEFAULT_BOLD);
        actionBtn.setTextColor(Color.WHITE);
        actionBtn.setMinimumWidth(dp(activity, 112));
        actionBtn.setMinWidth(dp(activity, 112));
        actionBtn.setPadding(dp(activity, 16), dp(activity, 10), dp(activity, 16), dp(activity, 10));

        if (isDownloading) {
            actionBtn.setText(progressVal + "%...");
            actionBtn.setEnabled(false);
            actionBtn.setBackground(roundRect(activity, C_SLATE_BTN, 8, C_ACCENT, 1));
        } else if (installed) {
            actionBtn.setText("REMOVER");
            actionBtn.setBackground(roundRect(activity, C_SLATE_BTN, 8, C_CARD_BORDER, 1));
        } else {
            actionBtn.setText("BAIXAR");
            actionBtn.setBackground(roundRect(activity, C_ACCENT, 8, 0, 0));
        }

        topRow.addView(actionBtn);
        card.addView(topRow);

        // ---- PROGRESS BAR (visible while downloading) ----
        final ProgressBar pbar = new ProgressBar(
                activity, null, android.R.attr.progressBarStyleHorizontal
        );
        pbar.setMax(100);
        pbar.setProgress(progressVal);
        pbar.setProgressTintList(ColorStateList.valueOf(C_ACCENT));
        pbar.setProgressBackgroundTintList(ColorStateList.valueOf(Color.parseColor("#2A2F3D")));
        LinearLayout.LayoutParams pbLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(activity, 5)
        );
        pbLp.setMargins(0, dp(activity, 10), 0, 0);
        pbar.setVisibility(isDownloading ? View.VISIBLE : View.GONE);
        card.addView(pbar, pbLp);

        actionBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (downloadingFiles.contains(fileName)) return;

                if (target.exists() && target.length() > 0) {
                    boolean ok = target.delete();
                    setModEnabled(activity, modId, false);
                    Toast.makeText(
                            activity,
                            ok ? (name + " removido e desativado.") : "Erro ao remover mod.",
                            Toast.LENGTH_SHORT
                    ).show();
                    renderBrowser(state);
                    return;
                }

                if (fileUrl.isEmpty() || fileName.isEmpty()) {
                    Toast.makeText(activity, "Link inválido no catálogo.", Toast.LENGTH_SHORT).show();
                    return;
                }

                downloadingFiles.add(fileName);
                downloadProgress.put(fileName, 0);
                actionBtn.setEnabled(false);
                actionBtn.setText("0%...");
                actionBtn.setBackground(roundRect(activity, C_SLATE_BTN, 8, C_ACCENT, 1));
                pbar.setVisibility(View.VISIBLE);
                pbar.setProgress(0);

                downloadMod(state, modId, name, fileUrl, fileName, target, sha256, fileSize, pbar, actionBtn);
            }
        });

        return card;
    }

    private static View buildOfflineAccountPanel(final BrowserState state) {
        final Activity activity = state.activity;

        LinearLayout card = new LinearLayout(activity);
        card.setOrientation(LinearLayout.VERTICAL);
        int p = dp(activity, 20);
        card.setPadding(p, p, p, p);
        card.setBackground(roundRect(activity, C_CARD, 12, C_CARD_BORDER, 1));

        TextView heading = new TextView(activity);
        heading.setText("Conta Offline (Singleplayer / LAN)");
        heading.setTextColor(C_TEXT);
        heading.setTextSize(TypedValue.COMPLEX_UNIT_SP, 17);
        heading.setTypeface(Typeface.DEFAULT_BOLD);
        card.addView(heading);

        TextView sub = new TextView(activity);
        sub.setText(
                "Defina seu nick local salvo em horizon-player.txt. "
                        + "Usado em mundos singleplayer, LAN e servidores offline-mode sem login Microsoft."
        );
        sub.setTextColor(C_TEXT_MUTED);
        sub.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        sub.setPadding(0, dp(activity, 6), 0, dp(activity, 14));
        card.addView(sub);

        String currentNick = readOfflineName(activity);
        final TextView currentBadge = new TextView(activity);
        currentBadge.setText(currentNick.isEmpty()
                ? "Nick atual: padrão automático"
                : ("Nick atual: " + currentNick));
        currentBadge.setTextColor(currentNick.isEmpty() ? C_TEXT_MUTED : C_GREEN_TEXT);
        currentBadge.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        currentBadge.setTypeface(Typeface.DEFAULT_BOLD);
        currentBadge.setPadding(0, 0, 0, dp(activity, 10));
        card.addView(currentBadge);

        LinearLayout row = new LinearLayout(activity);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);

        final EditText input = new EditText(activity);
        input.setSingleLine(true);
        input.setHint("Digite seu nick (1–16 letras, números ou _)");
        input.setHintTextColor(C_TEXT_DIM);
        input.setTextColor(C_TEXT);
        input.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
        if (!currentNick.isEmpty()) {
            input.setText(currentNick);
        }
        input.setBackground(roundRect(activity, C_INPUT, 8, C_CARD_BORDER, 1));
        input.setPadding(dp(activity, 12), dp(activity, 10), dp(activity, 12), dp(activity, 10));
        LinearLayout.LayoutParams inLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f
        );
        inLp.setMargins(0, 0, dp(activity, 10), 0);
        row.addView(input, inLp);

        Button saveBtn = new Button(activity);
        saveBtn.setAllCaps(false);
        saveBtn.setText("SALVAR NICK");
        saveBtn.setTextColor(Color.WHITE);
        saveBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        saveBtn.setTypeface(Typeface.DEFAULT_BOLD);
        saveBtn.setBackground(roundRect(activity, C_GREEN, 8, 0, 0));
        saveBtn.setPadding(dp(activity, 18), dp(activity, 10), dp(activity, 18), dp(activity, 10));
        saveBtn.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                String nick = input.getText().toString().trim();
                if (!isValidOfflineName(nick)) {
                    Toast.makeText(
                            activity,
                            "Nick inválido (use 1–16 letras, números ou _).",
                            Toast.LENGTH_SHORT
                    ).show();
                    return;
                }
                if (writeOfflineName(activity, nick)) {
                    currentBadge.setText("Nick atual: " + nick);
                    currentBadge.setTextColor(C_GREEN_TEXT);
                    updateSidebarStyles(state);
                    Toast.makeText(
                            activity,
                            "Nick salvo: " + nick + ". Reinicie o app para aplicar.",
                            Toast.LENGTH_LONG
                    ).show();
                } else {
                    Toast.makeText(activity, "Erro ao salvar nick.", Toast.LENGTH_SHORT).show();
                }
            }
        });
        row.addView(saveBtn);
        card.addView(row);

        TextView note = new TextView(activity);
        note.setText("Dica: após salvar, feche e abra o app novamente. Os arquivos do jogo Minecraft 26.3 continuam precisando de uma cópia válida.");
        note.setTextColor(C_TEXT_DIM);
        note.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11);
        note.setPadding(0, dp(activity, 12), 0, 0);
        card.addView(note);

        return card;
    }

    private static TextView createBadge(Activity activity, String text, String bgHex, String textHex) {
        TextView tv = new TextView(activity);
        tv.setText(text);
        tv.setTextColor(Color.parseColor(textHex));
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 9);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setPadding(dp(activity, 6), dp(activity, 2), dp(activity, 6), dp(activity, 2));
        tv.setBackground(roundRect(activity, Color.parseColor(bgHex), 6, 0, 0));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        lp.setMargins(dp(activity, 6), 0, 0, 0);
        tv.setLayoutParams(lp);
        return tv;
    }

    private static void fetchCatalog(final BrowserState state, boolean force) {
        if (catalogLoading) return;
        if (catalogLoaded && !force) return;

        catalogLoading = true;
        catalogError = null;
        state.refreshBtn.setText("Carregando...");
        renderBrowser(state);

        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    byte[] data = httpGet(MOD_INDEX_URL, 0, null);
                    String jsonStr = new String(data, StandardCharsets.UTF_8);
                    JSONObject root = new JSONObject(jsonStr);
                    JSONArray projects = root.getJSONArray("projects");
                    final List<JSONObject> parsed = new ArrayList<JSONObject>();
                    for (int i = 0; i < projects.length(); i++) {
                        JSONObject p = projects.optJSONObject(i);
                        if (p != null) parsed.add(p);
                    }
                    state.activity.runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            cachedProjects.clear();
                            cachedProjects.addAll(parsed);
                            catalogLoaded = true;
                            catalogLoading = false;
                            catalogError = null;
                            state.refreshBtn.setText("↻  Atualizar");
                            renderBrowser(state);
                        }
                    });
                } catch (final Exception e) {
                    state.activity.runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            catalogLoading = false;
                            catalogError = e.getMessage() == null ? "erro de rede" : e.getMessage();
                            state.refreshBtn.setText("↻  Atualizar");
                            renderBrowser(state);
                        }
                    });
                }
            }
        }).start();
    }

    private static void fetchIconAsync(
            final BrowserState state,
            final String iconUrl,
            final LinearLayout iconFrame,
            final int iconPx
    ) {
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    byte[] bytes = httpGet(iconUrl, 0, null);
                    final Bitmap bmp = BitmapFactory.decodeByteArray(bytes, 0, bytes.length);
                    if (bmp == null) return;
                    iconCache.put(iconUrl, bmp);
                    state.activity.runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            if (!state.isAlive()) return;
                            iconFrame.removeAllViews();
                            ImageView iv = new ImageView(state.activity);
                            iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
                            iv.setImageBitmap(bmp);
                            iconFrame.addView(
                                    iv,
                                    new LinearLayout.LayoutParams(
                                            iconPx - dp(state.activity, 4),
                                            iconPx - dp(state.activity, 4)
                                    )
                            );
                        }
                    });
                } catch (Exception ignored) {}
            }
        }).start();
    }

    private interface ProgressCallback {
        void onProgress(int percent);
    }

    private static void downloadMod(
            final BrowserState state,
            final String modId,
            final String modName,
            final String urlStr,
            final String fileName,
            final File target,
            final String expectedSha256,
            final long expectedSize,
            final ProgressBar pbar,
            final Button actionBtn
    ) {
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    byte[] bytes = httpGet(urlStr, expectedSize, new ProgressCallback() {
                        int lastPct = -1;

                        @Override
                        public void onProgress(final int pct) {
                            if (pct == lastPct) return;
                            lastPct = pct;
                            downloadProgress.put(fileName, pct);
                            state.activity.runOnUiThread(new Runnable() {
                                @Override
                                public void run() {
                                    if (!state.isAlive()) return;
                                    pbar.setProgress(pct);
                                    actionBtn.setText(pct + "%...");
                                }
                            });
                        }
                    });

                    if (expectedSha256 != null && !expectedSha256.isEmpty()) {
                        String actual = sha256Hex(bytes);
                        if (!actual.equalsIgnoreCase(expectedSha256)) {
                            throw new SecurityException("SHA-256 inválido!");
                        }
                    }

                    File parent = target.getParentFile();
                    if (parent != null && !parent.exists()) parent.mkdirs();
                    File tmp = new File(parent, fileName + ".part");
                    try (FileOutputStream fos = new FileOutputStream(tmp)) {
                        fos.write(bytes);
                    }
                    if (target.exists()) target.delete();
                    if (!tmp.renameTo(target)) {
                        throw new IllegalStateException("Não foi possível salvar o arquivo.");
                    }

                    // Enable this mod inside Horizon's <home>/horizon-mods.txt
                    setModEnabled(state.activity, modId, true);

                    state.activity.runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            downloadingFiles.remove(fileName);
                            downloadProgress.remove(fileName);
                            Toast.makeText(
                                    state.activity,
                                    modName + " instalado!",
                                    Toast.LENGTH_SHORT
                            ).show();
                            renderBrowser(state);
                        }
                    });
                } catch (final Exception e) {
                    state.activity.runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            downloadingFiles.remove(fileName);
                            downloadProgress.remove(fileName);
                            Toast.makeText(
                                    state.activity,
                                    "Erro ao baixar " + modName + ": " + e.getMessage(),
                                    Toast.LENGTH_LONG
                            ).show();
                            renderBrowser(state);
                        }
                    });
                }
            }
        }).start();
    }

    private static byte[] httpGet(String urlStr, long fallbackTotal, ProgressCallback cb) throws Exception {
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
            long total = conn.getContentLengthLong();
            if (total <= 0) total = fallbackTotal;
            try (InputStream in = conn.getInputStream();
                 ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                byte[] buf = new byte[16384];
                long done = 0;
                int n;
                while ((n = in.read(buf)) >= 0) {
                    out.write(buf, 0, n);
                    done += n;
                    if (cb != null && total > 0) {
                        int pct = (int) Math.min(99L, (done * 100L) / total);
                        cb.onProgress(pct);
                    }
                }
                if (cb != null) cb.onProgress(100);
                return out.toByteArray();
            } finally {
                conn.disconnect();
            }
        }
        throw new IllegalStateException("Muitos redirecionamentos");
    }

    private static File gameHomeDir(Activity activity) {
        File dir = new File(activity.getFilesDir(), "game");
        if (!dir.exists()) dir.mkdirs();
        return dir;
    }

    private static File modsDir(Activity activity) {
        File dir = new File(gameHomeDir(activity), "horizon-mods");
        if (!dir.exists()) dir.mkdirs();
        return dir;
    }

    private static void setModEnabled(Activity activity, String modId, boolean enabled) {
        if (modId == null || modId.isEmpty()) return;
        File file = new File(gameHomeDir(activity), "horizon-mods.txt");
        String key = "mod." + modId + ":";
        String entry = key + (enabled ? "true" : "false");
        List<String> lines = new ArrayList<String>();
        boolean updated = false;
        if (file.exists()) {
            try {
                String existing = new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8);
                String[] raw = existing.split("\n");
                for (int i = 0; i < raw.length; i++) {
                    String line = raw[i].replace("\r", "");
                    if (line.trim().isEmpty()) continue;
                    if (line.startsWith(key)) {
                        lines.add(entry);
                        updated = true;
                    } else {
                        lines.add(line);
                    }
                }
            } catch (Exception ignored) {}
        }
        if (!updated) {
            lines.add(entry);
        }
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < lines.size(); i++) {
            sb.append(lines.get(i)).append('\n');
        }
        try (FileOutputStream fos = new FileOutputStream(file)) {
            fos.write(sb.toString().getBytes(StandardCharsets.UTF_8));
        } catch (Exception ignored) {}
    }

    private static boolean isFileInstalled(Activity activity, String fileName) {
        if (fileName == null || fileName.isEmpty()) return false;
        File f = new File(modsDir(activity), fileName);
        return f.exists() && f.length() > 0;
    }

    private static int countInstalledFiles(Activity activity) {
        File dir = modsDir(activity);
        File[] files = dir.listFiles();
        if (files == null) return 0;
        int n = 0;
        for (int i = 0; i < files.length; i++) {
            String nm = files[i].getName().toLowerCase(Locale.ROOT);
            if (files[i].isFile() && files[i].length() > 0
                    && (nm.endsWith(".hmod") || nm.endsWith(".hnmod"))) {
                n++;
            }
        }
        return n;
    }

    private static boolean matchesSearch(JSONObject proj, String q) {
        if (q == null || q.isEmpty()) return true;
        if (proj.optString("name", "").toLowerCase(Locale.ROOT).contains(q)) return true;
        if (proj.optString("summary", "").toLowerCase(Locale.ROOT).contains(q)) return true;
        if (proj.optString("id", "").toLowerCase(Locale.ROOT).contains(q)) return true;
        JSONArray tags = proj.optJSONArray("tags");
        if (tags != null) {
            for (int i = 0; i < tags.length(); i++) {
                if (tags.optString(i, "").toLowerCase(Locale.ROOT).contains(q)) return true;
            }
        }
        return false;
    }

    private static JSONObject latestVersion(JSONObject proj) {
        JSONArray versions = proj.optJSONArray("versions");
        return (versions != null && versions.length() > 0) ? versions.optJSONObject(0) : null;
    }

    private static String getVersion(JSONObject proj) {
        JSONObject v = latestVersion(proj);
        return v != null ? v.optString("version", "?") : "?";
    }

    private static JSONObject getFileObj(JSONObject proj) {
        JSONObject v = latestVersion(proj);
        return v != null ? v.optJSONObject("file") : null;
    }

    private static String getFileName(JSONObject proj) {
        JSONObject f = getFileObj(proj);
        return f != null ? f.optString("name", "") : "";
    }

    private static String getFileUrl(JSONObject proj) {
        JSONObject f = getFileObj(proj);
        return f != null ? f.optString("url", "") : "";
    }

    private static long getFileSize(JSONObject proj) {
        JSONObject f = getFileObj(proj);
        return f != null ? f.optLong("size", 0L) : 0L;
    }

    private static String getFileSha256(JSONObject proj) {
        JSONObject f = getFileObj(proj);
        return f != null ? f.optString("sha256", "") : "";
    }

    private static String getFirstAuthor(JSONObject proj) {
        JSONArray arr = proj.optJSONArray("authors");
        return (arr != null && arr.length() > 0) ? arr.optString(0, "") : "";
    }

    private static String getFirstCategory(JSONObject proj) {
        JSONArray arr = proj.optJSONArray("categories");
        return (arr != null && arr.length() > 0) ? arr.optString(0, "") : "";
    }

    private static String getTagsLine(JSONObject proj) {
        JSONArray arr = proj.optJSONArray("tags");
        if (arr == null || arr.length() == 0) return "";
        StringBuilder sb = new StringBuilder();
        int max = Math.min(3, arr.length());
        for (int i = 0; i < max; i++) {
            String t = arr.optString(i, "");
            if (t.isEmpty()) continue;
            if (sb.length() > 0) sb.append(", ");
            sb.append('#').append(t);
        }
        return sb.toString();
    }

    private static String monogram(String name) {
        String trimmed = name == null ? "M" : name.trim();
        if (trimmed.isEmpty()) return "M";
        String[] parts = trimmed.split("\\s+");
        if (parts.length >= 2 && !parts[0].isEmpty() && !parts[1].isEmpty()) {
            return ("" + parts[0].charAt(0) + parts[1].charAt(0)).toUpperCase(Locale.ROOT);
        }
        return trimmed.substring(0, Math.min(2, trimmed.length())).toUpperCase(Locale.ROOT);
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
                new File(gameHomeDir(activity), "horizon-player.txt"),
                new File(activity.getFilesDir(), "horizon-player.txt"),
                activity.getExternalFilesDir(null) != null
                        ? new File(activity.getExternalFilesDir(null), "horizon-player.txt") : null
        };
        for (int i = 0; i < candidates.length; i++) {
            File f = candidates[i];
            if (f == null || !f.exists()) continue;
            try {
                String text = new String(Files.readAllBytes(f.toPath()), StandardCharsets.UTF_8);
                String[] lines = text.split("\n");
                for (int j = 0; j < lines.length; j++) {
                    String trimmed = lines[j].replace("\r", "");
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
                new File(gameHomeDir(activity), "horizon-player.txt"),
                new File(activity.getFilesDir(), "horizon-player.txt"),
                activity.getExternalFilesDir(null) != null
                        ? new File(activity.getExternalFilesDir(null), "horizon-player.txt") : null
        };
        for (int i = 0; i < targets.length; i++) {
            File f = targets[i];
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

    private static String sha256Hex(byte[] data) throws Exception {
        MessageDigest md = MessageDigest.getInstance("SHA-256");
        byte[] digest = md.digest(data);
        StringBuilder sb = new StringBuilder(digest.length * 2);
        for (int i = 0; i < digest.length; i++) {
            sb.append(String.format(Locale.ROOT, "%02x", digest[i]));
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

    private static GradientDrawable roundRect(
            Activity activity,
            int fillColor,
            int radiusDp,
            int strokeColor,
            int strokeDp
    ) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(fillColor);
        d.setCornerRadius(dp(activity, radiusDp));
        if (strokeDp > 0 && strokeColor != 0) {
            d.setStroke(dp(activity, strokeDp), strokeColor);
        }
        return d;
    }

    private static int dp(Activity activity, int value) {
        return Math.round(TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP,
                value,
                activity.getResources().getDisplayMetrics()
        ));
    }
}
