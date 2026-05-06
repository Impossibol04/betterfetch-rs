pub fn print(style: &str, size: &str, ascii: bool, left_pad: usize) {
    if style == "none" { return; }

    let block = match size { "small" => "  ", "large" => "    ", _ => "   " };
    let pad   = " ".repeat(left_pad);
    println!();

    match style {
        "gradient" if !ascii => {
            print!("{pad}");
            for c in 16u8..=51 { print!("\x1b[48;5;{c}m{block}"); }
            println!("\x1b[0m");
            print!("{pad}");
            for c in [51u8,50,49,48,47,46,45,123,122,121,120,119,118,117] {
                print!("\x1b[48;5;{c}m{block}");
            }
            println!("\x1b[0m");
        }
        "ansi8" => {
            print!("{pad}");
            for c in [40u8,41,42,43,44,45,46,47] { print!("\x1b[{c}m{block}"); }
            println!("\x1b[0m");
        }
        _ => {
            // ansi16 default — two rows
            print!("{pad}");
            for c in [40u8,41,42,43,44,45,46,47] { print!("\x1b[{c}m{block}"); }
            println!("\x1b[0m");
            print!("{pad}");
            for c in [100u8,101,102,103,104,105,106,107] { print!("\x1b[{c}m{block}"); }
            println!("\x1b[0m");
        }
    }
}
