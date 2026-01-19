use std::{fs::File, io::BufReader};

use dmi::{dirs::Dirs, icon::Icon};

fn main() {
    let file = File::open("test.dmi").unwrap();
    let reader = BufReader::new(file);
    let dmi = Icon::load(reader).unwrap();

    let state = dmi.states.first().unwrap();
    let dir = Dirs::SOUTH;
    for i in 1..state.frames + 1 {
        let data = state.get_image(&dir, i).unwrap();
        let _ = data.save(format!("frame_{}.png", i));
    }
}
