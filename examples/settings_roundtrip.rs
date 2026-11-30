use std::path::PathBuf;
use ledger::db::Database;
use ledger::models::Settings;

fn main() {
    let path = PathBuf::from("/tmp/settings_test.db");
    let _ = std::fs::remove_file(&path);
    {
        let db = Database::open(&path).unwrap();
        let mut s = Settings::default();
        s.company_name = "Acme".to_string();
        s.company_logo_path = "/tmp/logo.png".to_string();
        s.bank_name = "First National".to_string();
        s.payment_link = "https://pay.example".to_string();
        db.save_settings(&s).unwrap();
    }
    let db = Database::open(&path).unwrap();
    let s = db.get_settings().unwrap();
    println!("name={}", s.company_name);
    println!("logo={}", s.company_logo_path);
    println!("bank={}", s.bank_name);
    println!("link={}", s.payment_link);
}
