#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Otwiera odnośniki z target="_blank" (m.in. sejm.gov.pl) w domyślnej
        // przeglądarce zamiast blokować je w osadzonym widoku aplikacji.
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("Błąd podczas uruchamiania aplikacji 321 Wiejska");
}
