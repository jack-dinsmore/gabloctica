use std::{env, fs, path::Path};

fn load_all_blocks() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let src = "../assets/scripts";
    println!("cargo:rerun-if-changed={}", src);
    
    let mut include_text = "lazy_static!{
    static ref COMPILED_SCRIPTS: FxHashMap<&'static str, &'static [u8]> = {
        let mut scripts: FxHashMap<&'static str, &'static [u8]> = FxHashMap::default();".to_owned();
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() { continue; }
        match path.extension() {
            None => continue,
            Some(s) => if s.to_str() != Some("bisc") {continue}
        };
        
        let bytes = match biscuit::compile_file(&path.to_string_lossy()) {
            Ok(b) => b,
            Err(e) => {
                println!("cargo::error={}", e);
                std::process::exit(1);
            }
        };
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let bin_file = Path::new(&out_dir).join(format!("{}.b", name));
        fs::write(&bin_file, bytes).unwrap();

        include_text = format!("{}\n        scripts.insert(\"{}\", include_bytes!(\"{}\"));", include_text, name, bin_file.to_string_lossy());
    }

    include_text = format!("{}\n        scripts\n    }};\n}}", include_text);
    fs::write(Path::new(&out_dir).join("scripts.rs"), include_text).unwrap();
}

fn load_all_shaders() {
    for filename in fs::read_dir("src/shaders").unwrap() {
        let filename = filename.unwrap().file_name();
        let filename = filename.to_str().unwrap();
        let compiled_code = wesl::Compiler::default().compile(&format!("src/shaders/{}", filename)).unwrap();
        compiled_code.emit_rerun_if_changed();
        compiled_code.write_artifact(&filename[..filename.len() - 5])
    }
}

fn main() {
    load_all_blocks();
    load_all_shaders();
}