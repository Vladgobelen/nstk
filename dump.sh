#!/bin/bash
# dump.sh — собирает исходники nstk в один файл для удобного чтения.
# Использование: ./dump.sh [output.txt]
# По умолчанию пишет в nstk_dump.txt.

OUT="${1:-nstk_dump.txt}"
ROOT="$(cd "$(dirname "$0")" && pwd)"

# Что включаем (по расширению).
EXTENSIONS=("rs" "toml" "sh" "md" "txt")

# Что исключаем (по пути).
EXCLUDES=(
    "target"
    ".git"
    "Cargo.lock"
    "nstk_dump.txt"
    "dump.sh"
    ".idea"
    ".vscode"
)

echo "=== NSTK project dump ===" > "$OUT"
echo "=== Generated: $(date) ===" >> "$OUT"
echo "=== Root: $ROOT ===" >> "$OUT"
echo "" >> "$OUT"

# Функция проверки исключений
should_exclude() {
    local path="$1"
    for ex in "${EXCLUDES[@]}"; do
        if [[ "$path" == *"/$ex"* ]] || [[ "$path" == *"/$ex" ]]; then
            return 0
        fi
    done
    return 1
}

# Функция проверки расширения
should_include() {
    local path="$1"
    for ext in "${EXTENSIONS[@]}"; do
        if [[ "$path" == *".$ext" ]]; then
            return 0
        fi
    done
    return 1
}

# Обходим проект nstk
proj_path="$ROOT"
if [[ ! -d "$proj_path" ]]; then
    echo "Error: directory not found: $proj_path"
    exit 1
fi

echo "" >> "$OUT"
echo "############################################################" >> "$OUT"
echo "### PROJECT: nstk" >> "$OUT"
echo "############################################################" >> "$OUT"
echo "" >> "$OUT"

# Находим все файлы нужных расширений, сортируем
find "$proj_path" -type f \( -name "*.rs" -o -name "*.toml" -o -name "*.sh" -o -name "*.md" -o -name "*.txt" \) | sort | while read -r file; do
    if should_exclude "$file"; then
        continue
    fi
    if ! should_include "$file"; then
        continue
    fi

    rel="${file#$ROOT/}"
    echo "=== FILE: $rel ===" >> "$OUT"
    echo '```' >> "$OUT"
    cat "$file" >> "$OUT"
    echo '```' >> "$OUT"
    echo "" >> "$OUT"
done

echo "=== Done. Written to $OUT ==="
echo "=== Size: $(du -h "$OUT" | cut -f1) ==="