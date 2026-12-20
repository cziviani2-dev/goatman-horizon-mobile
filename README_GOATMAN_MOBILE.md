# Goatman Horizon Mobile (Android APK)

Baseado em `MocLG/horizon-android`, ja personalizado com:
- Nome do app: **Goatman Horizon** (`com.goatman.horizon`)
- Catalogo padrao da aba **Mods** em `launcher/src/browser/horizon.rs` (`INDEX_URL`)
- Workflow do **GitHub Actions** (`.github/workflows/android.yml`) ajustado para compilar e gerar o `.apk` (`horizon-android-apk`) mesmo **sem** secrets de assinatura (usa debug keystore automaticamente).

## Como gerar o APK na nuvem (gratis, sem baixar Android NDK no PC)
1. Crie um repositorio no seu GitHub chamado `goatman-horizon-mobile` (e opcionalmente `goatman-horizon-mods` com GitHub Pages para o `index.json`).
2. Troque `SEU_USUARIO` em:
   - `launcher/src/browser/horizon.rs` (`INDEX_URL`)
   - `goatman-registry/index.json`
3. Suba esta pasta para o repositorio `goatman-horizon-mobile` na branch `main`.
4. Abra a aba **Actions** -> **Android APK** -> baixe o artifact `horizon-android-apk` com o `.apk` pronto para instalar no celular!

## Mods prontos para subir nos Releases do repositorio de mods
- WASM (`mod.wasm` sandboxed): `../mobile/wasm/the_goatman_resurgence-wasm.hmod` e `../mobile/wasm/goatman_weapons-wasm.hmod`
- Fonte nativa (`.hnmod`): `../mobile/hnmod/the_goatman_resurgence.hnmod` e `../mobile/hnmod/goatman_weapons.hnmod`
