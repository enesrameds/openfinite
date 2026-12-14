use openfinite_lib::storage::Storage;

fn main() {
    let appdata = std::env::var("APPDATA").expect("APPDATA");
    let path = std::path::PathBuf::from(appdata)
        .join("com.openfinite.desktop")
        .join("openfinite.redb");
    let storage = Storage::open(path).expect("open storage");
    let settings = storage.load_settings().expect("load settings");
    println!("{settings:#?}");
}
