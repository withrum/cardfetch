# cardfetch 🎴

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)

Минималистичная, молниеносная CLI-утилита на Rust (альтернатива `fastfetch` / `neofetch`), которая отображает системную информацию в виде аккуратной карточки.

<img width="500" height="300" alt="image" src="https://github.com/user-attachments/assets/3c350b64-1b69-4ac3-9d20-ac0f022e5db8" /> <img width="500" height="300" alt="image" src="https://github.com/user-attachments/assets/b8f03719-7338-4b7e-8495-e20088d169f2" />

## ⚡ Бенчмарки и оптимизация

Замеры производительности проводились на Linux (EndeavourOS, ядро 7.2.11-zen, 100 итераций):

| Утилита | Размер бинарника | Среднее время (mean) | Мин. время (min) | Ускорение |
| :--- | :---: | :---: | :---: | :---: |
| **`cardfetch`** | **~404 КиБ** | **0.68 мс** | **0.62 мс** | **~21x быстрее** |
| `fastfetch` | ~1.87 МиБ | 14.20 мс | 13.49 мс | baseline |

### За счет чего достигнута такая скорость и компактность:
1. **Прямой парсинг системных структур**: прямое чтение `/proc` (`uptime`, `meminfo`, `osrelease`, `cpuinfo`, `loadavg`), `/sys/class/power_supply` и системных вызовов `libc::statvfs` / `libc::getifaddrs` (для RPM-дистрибутивов при наличии базы вызывается `rpm -qa`).
2. **Link-Time Optimization (LTO)**: `lto = true` устраняет неиспользуемый код между модулями и зависимостями на этапе линковки.
3. **Единый блок кодогенерации**: `codegen-units = 1` обеспечивает максимальный инлайнинг функций компилятором LLVM.
4. **Удаление отладочных символов**: `strip = true` отсекает таблицы символов.
5. **Отключение раскрутки стека при панике**: `panic = "abort"` устраняет избыточный runtime-оверхед.

## Особенности
- **Мгновенный отклик (< 1 мс)**: собираются только включённые модули.
- **Цветовая палитра терминала**: стандартные ANSI-цвета (0–7 / 8–15), автоматически отключаются при выводе в pipe или при установленной `NO_COLOR`.
- **Стили рамок и ASCII-режим**: `rounded`, `sharp`, `double`, `heavy`, `ascii`, `none`, а также `--no-icons` и `--ascii` для TTY/SSH без Nerd Fonts.
- **Защита от переполнения ширины**: автоматическое определение ширины терминала (`TIOCGWINSZ`) и аккуратная обрезка слишком длинных значений.
- **Пакетные менеджеры**: `pacman`, `dpkg` (только `install ok installed`), `rpm`, `flatpak`, `snap` (без дубликатов ревизий), `apk`, `portage` (Gentoo), `brew` (Linuxbrew), `nix`, `xbps`.
- **Минимум зависимостей**: только легковесные `libc` и `unicode-width`.
- **Конфиг-файл и JSON-вывод**: `~/.config/cardfetch/config` и `--json`.

## Установка и сборка

Требуется [Rust](https://rustup.rs/). Для иконок рекомендуется шрифт с поддержкой [Nerd Fonts](https://www.nerdfonts.com/) (иначе используйте `--no-icons` или `--ascii`).

```bash
# Клонирование репозитория
git clone https://github.com/withrum/cardfetch.git
cd cardfetch

# Сборка бинарника
cargo build --release

# Или прямая установка в систему
cargo install --path .
```
### Запуск в Docker

```bash
# Сборка образа
docker build -t cardfetch .

# Запуск контейнера
docker run --rm cardfetch
```

### Arch Linux (AUR `PKGBUILD`)
```bash
makepkg -si
```

### Docker (статический образ `FROM scratch`)
```bash
docker build -t cardfetch .
docker run --rm -t cardfetch
```

## Флаги

- `-b, --border <color>` — цвет рамки (`black`, `red`, `green`, `yellow`, `blue`, `magenta`, `purple`, `cyan`, `white`, `gray`, `grey`, `dim`).
- `-s, --style <style>` — стиль рамки (`rounded`, `sharp`, `double`, `heavy`, `ascii`, `none`).
- `-m, --modules <list>` — список модулей через запятую или пробел, либо `all` (`os`, `kernel`, `uptime`, `wm`, `shell`, `terminal`, `cpu`, `pkgs`, `memory`, `disk`, `battery`, `ip`, `load`).
- `-d, --disk <path>` — точка монтирования для модуля `disk` (по умолчанию `/`).
- `-c, --config <path>` — путь к конфиг-файлу (по умолчанию `~/.config/cardfetch/config`).
- `-t, --no-title` — скрыть заголовок `user@host`.
- `-p, --palette-all` — вывести расширенную палитру (ANSI 0–7 и 8–15).
- `--no-palette` — скрыть палитру цветов.
- `--no-icons` — скрыть иконки Nerd Fonts.
- `--ascii` — ASCII-режим (рамки, маркеры, прогресс-бары и отключение иконок).
- `--no-color` — отключить ANSI-цвета (также учитывается переменная `NO_COLOR` и вывод в pipe).
- `--bars` — отображать прогресс-бары для памяти и диска.
- `--json` — вывести все поля в формате JSON.
- `-h, --help` — справка.
- `-v, --version` — версия программы.

По умолчанию отображаются модули: `os,kernel,uptime,wm,shell,pkgs,memory,disk`.

### Переменные окружения
```bash
export CARDFETCH_BORDER=cyan
export NO_COLOR=1
```

## Конфигурационный файл

Файл `~/.config/cardfetch/config` (или `$XDG_CONFIG_HOME/cardfetch/config`) использует простой формат `key = value`:

```ini
# Пример конфигурации cardfetch
border = cyan
style = rounded
title = true
palette = true
palette_all = false
icons = true
bars = true
disk = /
modules = os, kernel, uptime, wm, shell, terminal, cpu, pkgs, memory, disk, battery, ip, load
```

Приоритет настроек: значения по умолчанию → конфиг-файл → переменные окружения (`CARDFETCH_BORDER`, `NO_COLOR`, TTY) → флаги CLI.

## Лицензия

MIT © 2026 withrum
