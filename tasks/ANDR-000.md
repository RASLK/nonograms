# ANDR-000 — APK на Galaxy S25 Ultra

**Дата:** 2026-08-17  
**Статус:** сделано (сборка есть; установка — когда телефон в `adb devices`)

- Крейт `nonograms-app` (Slint + `android_main`)
- NDK r28.2, ABI только arm64, ELF LOAD align 16 KiB
- `cargo apk build -p nonograms-app --lib --target aarch64-linux-android --release`
- Артефакт: `target/release/apk/nonograms.apk` (~6.3 MiB)
- Подпись: локальный `.local/nonograms-release.keystore` (gitignore), не Play
