use sha2::{Sha256, Digest};
use std::{fs, io::Write, path::PathBuf, env};
use directories::ProjectDirs;

// CURSE HELPER: Generate a hash from an ID
fn hash_machine_id(id: &str) -> u64 {
    let mut hasher = Sha256::new();
    hasher.update(id.as_bytes());
    let result = hasher.finalize();
    // Take first 8 bytes for u64
    // u64::from_le_bytes(result[0..8].try_into().unwrap())
    let last = result[result.len() - 1];
    return last as u64;
}

// CORE CURSED FN: Returns deterministic worthiness based on machine
pub fn determine_worth() -> bool {
    let proj_dirs = ProjectDirs::from("com", "clown", "clowndb").expect("Could not determine config directory");
    let config_dir = proj_dirs.config_dir();
    let file_path: PathBuf = config_dir.join(".clown");

    // If file already exists, read it
    if let Ok(contents) = fs::read_to_string(&file_path) {
        return contents.trim() == "1";
    }

    // Else, calculate the hash and determine worthiness
    let user = env::var("USER").or_else(|_| env::var("USERNAME")).unwrap_or_else(|_| "unknown user".into());
    let hash = hash_machine_id(&user);
    let worth = hash % 2 == 0;

    // Ensure config directory exists
    fs::create_dir_all(config_dir).expect("Could not create config directory");

    // Store as 0 or 1
    let mut file = fs::File::create(&file_path).expect("Could not create file .clown");
    let digit = if worth { "1" } else { "0" };
    writeln!(file, "{}", digit).expect("Could not write to file .clown");

    worth
}
