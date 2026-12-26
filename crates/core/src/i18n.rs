//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En = 0,
    Pl = 1,
    Th = 2,
}

static LOCALE: AtomicU8 = AtomicU8::new(Locale::En as u8);

pub fn set_locale(l: Locale) {
    LOCALE.store(l as u8, Ordering::Relaxed);
}
pub fn locale() -> Locale {
    match LOCALE.load(Ordering::Relaxed) {
        1 => Locale::Pl,
        2 => Locale::Th,
        _ => Locale::En,
    }
}
pub fn set_polish(on: bool) {
    set_locale(if on { Locale::Pl } else { Locale::En });
}
pub fn polish() -> bool {
    locale() == Locale::Pl
}
pub fn thai() -> bool {
    locale() == Locale::Th
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}
fn th_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("th.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    match locale() {
        Locale::Pl => table().get(en).copied().unwrap_or(en),
        Locale::Th => th_table().get(en).copied().unwrap_or(en),
        Locale::En => en,
    }
}
pub fn known(en: &str) -> bool {
    table().contains_key(en)
}
pub fn known_th(en: &str) -> bool {
    th_table().contains_key(en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = match locale() {
        Locale::Th => th_table().get(one).copied().unwrap_or(one),
        Locale::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Locale::En if n == 1 => one,
        Locale::En => many,
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_TH: [&str; 12] = ["มกราคม", "กุมภาพันธ์", "มีนาคม", "เมษายน", "พฤษภาคม", "มิถุนายน", "กรกฎาคม", "สิงหาคม", "กันยายน", "ตุลาคม", "พฤศจิกายน", "ธันวาคม"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_TH: [&str; 7] = ["วันจันทร์", "วันอังคาร", "วันพุธ", "วันพฤหัสบดี", "วันศุกร์", "วันเสาร์", "วันอาทิตย์"];
const SHORT_TH: [&str; 7] = ["จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส.", "อา."];

pub fn weekday(w: usize) -> &'static str {
    match locale() {
        Locale::Pl => DAYS_PL[w % 7],
        Locale::Th => DAYS_TH[w % 7],
        Locale::En => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match locale() {
        Locale::Pl => SHORT_PL[w % 7],
        Locale::Th => SHORT_TH[w % 7],
        Locale::En => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Pl => MONTHS_PL_NOM[i],
        Locale::Th => MONTHS_TH[i],
        Locale::En => MONTHS[i],
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `วันพฤหัสบดีที่ 24 ธันวาคม`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Locale::Th => format!("{}ที่ {} {}", DAYS_TH[d.weekday() % 7], d.d, MONTHS_TH[i]),
        Locale::En => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_polish(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_polish(false);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
    #[test]
    fn thai_table_loaded() {
        assert_eq!(th_table().get("AI limits").copied(), Some("ลิมิต AI"));
        assert_eq!(th_table().get("file").copied(), Some("ไฟล์"));
        assert_eq!(MONTHS_TH[11], "ธันวาคม");
        assert_eq!(DAYS_TH[3], "วันพฤหัสบดี");
    }
}
