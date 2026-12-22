use std::fs;
use std::path::{PathBuf, Path};

fn list_files_indir(dir_path :&str) -> std::io::Result<()>{
    let entries = fs::read_dir(dir_path)?;

    let mut folders = Vec::new();

    for entry in entries{

        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            
            // 3. Extract the file name
            // path.file_name() returns an OsStr, so we convert it to a string slice
            let file_name = path.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("Unknown Name")
                .to_string();

            // 4. Extract the extension
            let extension = path.extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("No Extension")
                .to_string();
            //check if folder exitsts if no create if no 
            // just add straight using rename
           let mut target_dir = PathBuf::from(dir_path);
            target_dir.push(&extension); 

            // 3. Track if we've created this folder already
            if !folders.contains(&extension) {
                // If the folder doesn't exist on the hard drive yet, create it
                fs::create_dir_all(&target_dir)?;
                folders.push(extension.clone());
                println!("Created folder for: {extension}");
            }

            // 4. Create the final destination path for the file
            // This merges: "C:\Users\...\Downloads\txt" + "notes.txt"
            let final_file_path = target_dir.join(&file_name);

            // 5. Move the file into its new organized folder!
            // (Using the original 'path' we got from the loop)
            fs::rename(&path, &final_file_path)?;

            println!("Moved: {} -> {:?}", file_name, final_file_path);
        }
    }

    Ok(())
    

}

fn main() {
    //get the path to one of my folders 
    // loop through it all and arrange them according to extensions
    if let Err(_e) = list_files_indir(r"C:\Users\redwa\Downloads"){
        eprintln!("Error Something went wrong with path")
    }
}
