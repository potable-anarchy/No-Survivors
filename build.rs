use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=editor/GameOffEditor.dat");
    println!("cargo:rerun-if-changed=tools/extract_game.py");

    // The web editor has a tree tile in addition to the Fusion bank.
    const TREE: &str = "browser/public/assets/sprites/Tree.png";
    println!("cargo:rerun-if-changed={TREE}");
    let mut png = png::Decoder::new(fs::File::open(TREE).unwrap())
        .read_info()
        .unwrap();
    let mut pixels = [0; 16 * 16 * 4];
    let info = png
        .next_frame(&mut pixels)
        .expect("Cannot read editor tree sprite");
    assert_eq!(
        (info.width, info.height, info.color_type),
        (16, 16, png::ColorType::Rgba)
    );
    fs::write(out.join("tree.rgba"), pixels).unwrap();

    let status = Command::new("python3")
        .arg("tools/extract_game.py")
        .arg(out)
        .status()
        .expect("Building the original Fusion assets requires Python 3.9+");
    assert!(status.success(), "Could not extract Fusion assets");
}
