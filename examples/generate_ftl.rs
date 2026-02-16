use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Starting FTL file generation...");

    // 1. Define the mapping from CSV headers to locale directory names
    let mut locale_map = HashMap::new();
    locale_map.insert("English", "en-US");
    locale_map.insert("Chinese", "zh-CN");
    locale_map.insert("pt_BR", "pt-BR");
    locale_map.insert("pt_PT", "pt-PT");
    locale_map.insert("fr", "fr");
    locale_map.insert("de", "de");
    locale_map.insert("es", "es");
    locale_map.insert("ru", "ru");
    locale_map.insert("hi", "hi");
    locale_map.insert("ar", "ar");
    locale_map.insert("ja", "ja");
    locale_map.insert("ko", "ko");
    locale_map.insert("id", "id");
    locale_map.insert("it", "it");
    locale_map.insert("ur", "ur");
    locale_map.insert("uk", "uk");
    locale_map.insert("zh_TW", "zh-TW");

    // 2. Read the CSV file
    let csv_path = "examples/strings.csv";
    if !Path::new(csv_path).exists() {
        eprintln!("Error: CSV file not found at '{}'", csv_path);
        eprintln!("Please make sure the CSV file is in the project root directory.");
        return Err("CSV file not found".into());
    }
    let mut rdr = csv::Reader::from_path(csv_path)?;

    // 3. Get headers and prepare data storage
    let headers = rdr.headers()?.clone();
    let mut ftl_data: HashMap<String, String> = HashMap::new();

    // 4. Iterate through CSV records
    for result in rdr.records() {
        let record = result?;
        let key = match record.get(0) {
            Some(k) if !k.is_empty() => k,
            _ => continue, // Skip rows with no key
        };

        // Iterate through each language column for the current record
        for (i, header) in headers.iter().enumerate() {
            if let Some(locale_name) = locale_map.get(header) {
                if let Some(value) = record.get(i) {
                    if !value.is_empty() {
                        // Format the value for FTL (handle multi-line)
                        let ftl_entry = if value.contains('\n') {
                            // Indent all lines of a multi-line value
                            let indented_value = value.lines().collect::<Vec<_>>().join("\n    ");
                            format!("{} =\n    {}\n\n", key, indented_value)
                        } else {
                            format!("{} = {}\n\n", key, value)
                        };

                        ftl_data
                            .entry(locale_name.to_string())
                            .or_default()
                            .push_str(&ftl_entry);
                    }
                }
            }
        }
    }

    // 5. Write the generated data to FTL files
    let locales_dir = Path::new("locales");
    println!("Writing files to '{}' directory...", locales_dir.display());

    for (locale_name, ftl_content) in ftl_data {
        let locale_path = locales_dir.join(&locale_name);
        fs::create_dir_all(&locale_path)?;
        let ftl_file_path = locale_path.join("main.ftl");
        fs::write(&ftl_file_path, &ftl_content)?;
        println!("Generated: {}", ftl_file_path.display());
    }

    println!("FTL file generation complete!");
    Ok(())
}
