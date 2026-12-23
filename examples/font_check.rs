//! Проверка глифов в шрифте: эмодзи громкости + текстовые альтернативы.
//!
//! Запуск: cargo run --example font_check

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "/usr/share/fonts/corefonts/verdana.ttf";
    println!("font: {path}");
    let font = nstk::Font::load(path)?;

    let size = 16.0f32;

    // (символ, подпись)
    let chars: &[(char, &str)] = &[
        // ---- цветные эмодзи громкости ----
        ('\u{1F507}', "U+1F507 🔇 speaker mute"),
        ('\u{1F508}', "U+1F508 🔈 speaker"),
        ('\u{1F509}', "U+1F509 🔉 speaker low"),
        ('\u{1F50A}', "U+1F50A 🔊 speaker high"),
        ('\u{1F50B}', "U+1F50B 🔋 battery"),
        ('\u{1F3A7}', "U+1F3A7 🎧 headphones"),

        // ---- текстовые альтернативы ----
        ('\u{00D7}', "U+00D7 × multiply"),
        ('\u{25C0}', "U+25C0 ◀ black left triangle"),
        ('\u{25B6}', "U+25B6 ▶ black right triangle"),
        ('\u{25C4}', "U+25C4 ◄ left triangle"),
        ('\u{25BA}', "U+25BA ► right triangle"),
        ('\u{266A}', "U+266A ♪ eighth note"),
        ('\u{266B}', "U+266B ♫ beamed note"),
        ('\u{25CF}', "U+25CF ● black circle"),
        ('\u{25CB}', "U+25CB ○ white circle"),
        ('\u{2588}', "U+2588 █ full block"),
        ('\u{2584}', "U+2584 ▄ lower half block"),
        ('\u{2192}', "U+2192 → right arrow"),
        ('(',      "U+0028 ("),
        (')',      "U+0029 )"),
        ('[',      "U+005B ["),
        (']',      "U+005D ]"),
        ('!',      "U+0021 !"),
        ('*',      "U+002A *"),
        ('+',      "U+002B +"),
        ('-',      "U+002D -"),
    ];

    println!("\n{:<8} {:<10} {:<6} {:<6} {:<8} {}", "STATUS", "CHAR", "W", "H", "ADV", "NAME");
    println!("{}", "-".repeat(80));

    for &(ch, name) in chars {
        let (m, cov) = font.rasterize(ch, size);
        let nonempty = cov.iter().any(|&c| c > 0);
        let status = if m.width > 0 && m.height > 0 && nonempty {
            "OK"
        } else if m.width == 0 && m.height == 0 {
            "NO_GLYPH"
        } else {
            "EMPTY"
        };
        println!(
            "{:<8} U+{:04X}  {:<6} {:<6} {:<8} {}",
            status, ch as u32, m.width, m.height, format!("{:.1}", m.advance_width), name
        );
    }

    Ok(())
}
