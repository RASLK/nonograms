# ADR-004: Эталонное устройство Galaxy S25 Ultra

**Дата:** 2026-08-17  
**Статус:** Принято

## Контекст

Целевая платформа продукта — Android. Пользователь должен запускать Nonograms на обычном Samsung Galaxy S25 Ultra (sideload APK), без Google Play и без платной «лицензии на подпись».

S25 Ultra из коробки на Android 15+: только **arm64**, страницы памяти **16 KiB**. Нативная `.so`, выровненная на 4 KiB, на этом телефоне не загрузится.

## Решение

1. Эталонное устройство разработки и приёмки: **Samsung Galaxy S25 Ultra**.
2. Релизный ABI: только `aarch64-linux-android` / `arm64-v8a`.
3. NDK **r28.2** или новее (16 KiB alignment по умолчанию). Дополнительно: `rustflags` `-C link-arg=-Wl,-z,max-page-size=16384`.
4. UI: **Slint** в крейте `nonograms-app` (`cdylib` + `android_main`). Домен остаётся в `nonograms-core`.
5. Сборка APK: `cargo apk` + debug keystore для своей установки; release keystore — когда раздаём не себе.
6. `minSdk` 26, `targetSdk` 35, `applicationId` `app.nonograms`.
7. Play / AAB не блокируют sideload на свой телефон.

## Последствия

- Эмулятор x86_64 не является каналом приёмки; проверка — физический S25 Ultra (или другой arm64 с 16 KiB).
- Старый NDK (< r27 без флага) даст APK, который поставится, но упадёт при старте.
- На крейт UI разрешён `unsafe` только для экспорта `android_main`.
