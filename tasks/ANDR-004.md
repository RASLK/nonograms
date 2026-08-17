# ANDR-004 — GitHub APK и обновление из приложения

**Дата:** 2026-08-17  
**Статус:** сделано (репозиторий и первый зелёный Actions — после push в `main`)

- Workflow `.github/workflows/apk.yml`: test + signed APK + rolling release `apk`
- `latest.json` с `version_code` / URL APK
- Кнопка «Обновить» в Slint: сравнение `versionCode`, открытие APK URL
- `android.permission.INTERNET`, `version_code` в metadata `cargo-apk`
- ADR-005, переписан `docs/ANDROID.md`: основной канал — скачать APK с Releases
