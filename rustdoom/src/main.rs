use std::{env, process};

use linuxdoom::wad::Wad;

fn main() {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("Linux DOOM Rust port (in development)");
        eprintln!("Usage: linuxdoom-rs <IWAD-or-PWAD>");
        process::exit(2);
    };

    match Wad::open(path) {
        Ok(wad) => {
            println!(
                "Loaded {:?}: {} lumps",
                String::from_utf8_lossy(&wad.identifier),
                wad.lumps.len()
            );
            for name in ["PLAYPAL", "COLORMAP", "THINGS", "LINEDEFS", "SECTORS"] {
                if let Some(index) = wad.check_num_for_name(name) {
                    let lump = &wad.lumps[index];
                    println!("{name}: lump {index}, {} bytes", wad.lump(index).unwrap().len());
                    let _ = lump;
                }
            }
            println!("WAD reader initialized. Full game engine is not implemented yet.");
        }
        Err(error) => {
            eprintln!("Could not load WAD: {error}");
            process::exit(1);
        }
    }
}
