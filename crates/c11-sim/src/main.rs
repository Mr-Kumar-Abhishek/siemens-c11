//! Terminal simulator for the Siemens C11 `#![no_std]` Rust OS.

use std::io::{self, BufRead, Write};

use c11_drivers::keypad::{Key, KeyEvent};
use c11_drivers::lcd::AlphaLcd;
use c11_os::C11Os;

fn render_lcd_to_string(lcd: &AlphaLcd, casing: &str) -> String {
    let icons = lcd.icons;
    let sms_flag = if icons.sms_unread { "SMS" } else { "   " };
    let lck_flag = if icons.key_locked { "LCK" } else { "   " };
    let sil_flag = if icons.silent { "SIL" } else { "   " };
    let bl = if lcd.backlight { "*" } else { " " };

    let mut out = String::new();
    out.push_str(&format!("+-[SIEMENS C11:{casing}]+\n"));
    out.push_str(&format!(
        "|SIG:{} BAT:{} {} {} {}|\n",
        icons.signal_bars, icons.battery_bars, sms_flag, lck_flag, sil_flag
    ));
    out.push_str(&format!("|{} {:<12} {}|\n", bl, lcd.line_str(0), bl));
    out.push_str(&format!("|  {:<12}  |\n", lcd.line_str(1)));
    out.push_str(&format!("|  {:<12}  |\n", lcd.line_str(2)));
    out.push_str("+----------------+\n");
    out
}

fn map_char_to_key(ch: char) -> Option<KeyEvent> {
    let key = match ch {
        '0' => Key::Num0,
        '1' => Key::Num1,
        '2' => Key::Num2,
        '3' => Key::Num3,
        '4' => Key::Num4,
        '5' => Key::Num5,
        '6' => Key::Num6,
        '7' => Key::Num7,
        '8' => Key::Num8,
        '9' => Key::Num9,
        '*' => Key::Star,
        '#' => Key::Hash,
        'q' | 'Q' => Key::SoftLeft,
        'e' | 'E' => Key::SoftRight,
        'w' | 'W' => Key::Up,
        's' | 'S' => Key::Down,
        'c' | 'C' => Key::Call,
        'x' | 'X' => Key::End,
        _ => return None,
    };
    Some(KeyEvent::press(key))
}

fn run_demo() {
    let mut os = C11Os::new();
    os.boot();
    println!("=== [1] STANDBY (NO CLOCK) ===");
    print!("{}", render_lcd_to_string(&os.lcd, os.fs.casing_color.name()));

    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [2] MAIN MENU ===");
    print!("{}", render_lcd_to_string(&os.lcd, os.fs.casing_color.name()));

    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [3] PHONEBOOK (50 MAX) ===");
    print!("{}", render_lcd_to_string(&os.lcd, os.fs.casing_color.name()));

    os.handle_key(KeyEvent::press(Key::SoftRight));
    os.handle_key(KeyEvent::press(Key::Down));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [4] SMS INBOX ===");
    print!("{}", render_lcd_to_string(&os.lcd, os.fs.casing_color.name()));

    os.handle_key(KeyEvent::press(Key::End));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.handle_key(KeyEvent::press(Key::Up));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [5] SETTINGS -> 20 LANGUAGES ===");
    print!("{}", render_lcd_to_string(&os.lcd, os.fs.casing_color.name()));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--demo") {
        run_demo();
        return;
    }

    let mut os = C11Os::new();
    os.boot();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    println!("Siemens C11 Rust OS Simulator (type keys + Enter, '!' to quit)");
    println!("Keys: q=SoftL e=SoftR w=Up s=Down c=Call x=End 0-9 * #");

    loop {
        os.render();
        print!("{}", render_lcd_to_string(&os.lcd, os.fs.casing_color.name()));
        print!("> ");
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let trimmed = line.trim();
        if trimmed == "!" || trimmed == "quit" {
            break;
        }
        if trimmed.is_empty() {
            os.handle_tick(1000);
            continue;
        }
        for ch in trimmed.chars() {
            if let Some(ev) = map_char_to_key(ch) {
                os.handle_key(ev);
            }
        }
        os.handle_tick(1000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_renders_3x12_lcd() {
        let mut os = C11Os::new();
        os.boot();
        let out = render_lcd_to_string(&os.lcd, os.fs.casing_color.name());
        assert!(out.contains("SIEMENS 1800"));
        assert!(out.contains("C11 GSM1800"));
    }
}
