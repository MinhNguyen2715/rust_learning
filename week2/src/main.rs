// Làm 1 chương trình console cho phép nhập tùy chọn 1, 2, 3,... 6 và input để thao tác.
// Đọc, tạo mới, xóa registry value (DWORD, QWORD, String).
// Tạo mới, xóa, enum registry subkey

// define.rs
// thiserror; ?; box::leak 

mod errors;

use errors::{RegError, Result};
use std::io::{stdin, stdout, Write};
use winreg::enums::*;
use winreg::RegKey;

fn main() {
    println!("-------REGISTER OPERATION-------");
    let mut input = String::new();

    loop{
        println!("Select operation:");
        println!("1: Read value of a key");
        println!("2: Set value of a key");
        println!("3: Delete value of a key");
        println!("4: Create a registry subkey");
        println!("5: Delete a registry subkey");
        println!("6: Enumerate a registry subkey");
        println!("--------------------------------");

        let choice = match read_input(&mut input) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error: {e}");
                continue;
            }
        };

        if choice == "q" || choice == "exit" {
            break;
        }

        if let Err(e) = handle_choice(choice) {
            eprintln!("Error: {e}");
        }
        
        println!("-------------------")
    }
  
}

fn read_input(input: &mut String) -> Result<&str>{
    input.clear();
    stdin().read_line(input)?;
    Ok(input.trim()) 
}

fn handle_choice(choice: &str) -> Result<()> {
    match choice {
        "1" => {
            read_value()?; 
        }
        "2" => {
            set_value()?;
        },
        "3" => {
            delete_value()?;
        },
        "4" => {
            create_subkey()?;
        }
        "5" => {
            delete_subkey()?;
        }
        "6" => {
            enum_subkey()?;
        }
        other => return Err(RegError::InvalidOption(other.to_string())),
    }
    Ok(())
}

// HKEY_CURRENT_USER\Software\RustTest


fn read_value() -> Result<()>{
    println!("Enter registry path:");
    let path = get_path()?;

    let (hive, subkey) = extract_path(&path);

    let root = get_root(&hive)?;

    let key = if subkey.is_empty() {
        root
    } else {
        root.open_subkey(subkey)?
    };

    println!("Values under {path}:");
    for item in key.enum_values() {
        let (name, value) = item?;
        let display_name = if name.is_empty() { "(Default)" } else { &name };
        println!(" Name: {}", display_name);
        println!(" Type: {:?}", value.vtype);
        println!(" Value: {}\n", value);

    }

    Ok(())

}

fn set_value() -> Result<()>{
    println!("Enter registry path:");
    let path = get_path()?;

    let (hive, subkey) = extract_path(&path);

    let root = get_root(hive)?;

    if subkey.is_empty() {
        return Err(RegError::EmptySubkey);
    }

    let handle = root.open_subkey_with_flags(subkey, KEY_WRITE)?;

    let mut name_buf = String::new();
    let mut type_buf = String::new();
    let mut value_buf = String::new();

    print!("Name: ");
    stdout().flush()?;
    let name = read_input(&mut name_buf)?;

    print!("Type (1: String/SZ, 2: DWORD, 3: QWORD): ");
    stdout().flush()?;
    let vtype = read_input(&mut type_buf)?;

    print!("Value: ");
    stdout().flush()?;
    let value = read_input(&mut value_buf)?;

    match vtype {
        "1" => {
            handle.set_value(name, &value)?;
        }
        "2"  => {
            let num: u32 = value.parse()
                                .map_err(|_| RegError::InvalidInput(format!("'{value}' is not a valid DWORD (u32)")))?;
            handle.set_value(name, &num)?;
        }
        "3"  => {
            let num: u64 = value.parse()
                                .map_err(|_| RegError::InvalidInput(format!("'{value}' is not a valid QWORD (u64)")))?;
            handle.set_value(name, &num)?;
        }
        other => {
            return Err(RegError::InvalidInput(format!(
                "Unsupported type '{other}'. Choose 1 (SZ), 2 (DWORD), or 3 (QWORD)."
            )));
        }
    }

    let name = if !name.is_empty() {name} else {"(Default)"};
    println!("Set '{name}' = '{value}' under {path}");
    Ok(())
}

fn delete_value() -> Result<()>{
    println!("Enter registry path:");
    let path = get_path()?;

    let (hive, subkey) = extract_path(&path);

    let root = get_root(hive)?;

    if subkey.is_empty() {
        return Err(RegError::EmptySubkey);
    }

    let handle = root.open_subkey_with_flags(subkey, KEY_WRITE)?;

    let mut name_buf = String::new();

    print!("Name: ");
    stdout().flush()?;
    let name = read_input(&mut name_buf)?;

    handle.delete_value(name)?;

    let name = if !name.is_empty() {name} else {"(Default)"};
    println!("Deleted '{name}' from {path}");
    Ok(())
}

fn create_subkey() -> Result<()>{
    println!("Enter registry path:");
    let path = get_path()?;

    let (hive, subkey) = extract_path(&path);
    
    if subkey.is_empty() {
        return Err(RegError::EmptySubkey);
    }

    let root = get_root(hive)?;

    let (_settings, disp) = root.create_subkey(subkey)?;

    match disp {
        REG_CREATED_NEW_KEY => println!("A new key has been created"),
        REG_OPENED_EXISTING_KEY => println!("An existing key has been opened")
    }

    Ok(())
}

fn delete_subkey() -> Result<()>{
    println!("Enter registry path:");
    let path = get_path()?;
    let (hive, subkey) = extract_path(&path);
    let root = get_root(hive)?;
    if subkey.is_empty() {
            return Err(RegError::EmptySubkey);
        }

    let mut input = String::new();
    print!("Delete subkey and its children? (y/n): ");
    stdout().flush()?;
    let confirm = read_input(&mut input)?;

    if confirm.eq_ignore_ascii_case("y") {
        root.delete_subkey_all(subkey)?;
        println!("Deleted '{path}' and all subkeys");
    } else {
        root.delete_subkey(subkey)?;
        println!("Deleted empty subkey '{path}'");
    }

    Ok(())
}

fn enum_subkey() -> Result<()>{
    println!("Enter registry path:");
    let path = get_path()?;
    let (hive, subkey) = extract_path(&path);
    let root = get_root(hive)?;

    let target = if subkey.is_empty() {
        root
    } else {
        root.open_subkey(subkey)?
    };

    println!("Subkey of {path}");
    for key in target.enum_keys() {
        let name = key?; 
        println!("{name}");
    }

    Ok(())
}

fn get_path() -> Result<String>{
    let mut path = String::new();
    stdin().read_line(&mut path)?;
    Ok(path.trim().to_string())
}

fn extract_path(path: &str) -> (&str, &str){
    path.trim()
        .split_once('\\')
        .unwrap_or(((path.trim()),""))
}

fn get_root(hive: &str) -> Result<RegKey>{
    let key =match hive.to_uppercase().as_str() {
        "HKEY_CLASSES_ROOT"   | "HKCR" => RegKey::predef(HKEY_CLASSES_ROOT),
        "HKEY_CURRENT_USER"   | "HKCU" => RegKey::predef(HKEY_CURRENT_USER),
        "HKEY_LOCAL_MACHINE"  | "HKLM" => RegKey::predef(HKEY_LOCAL_MACHINE),
        "HKEY_USERS"          | "HKU"  => RegKey::predef(HKEY_USERS),
        "HKEY_CURRENT_CONFIG" | "HKCC" => RegKey::predef(HKEY_CURRENT_CONFIG),
        _ => return Err(RegError::UnknownHive(hive.to_string())),
    };

    Ok(key)
}