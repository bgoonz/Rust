pub mod data_types;
pub mod hello_world;
pub mod ownership;

// Toggle examples on/off here.
const RUN_HELLO_WORLD: bool = true;
const RUN_DATA_TYPES: bool = true;
const RUN_OWNERSHIP: bool = true;

pub fn run_enabled() {
    println!("Running enabled examples:\n");

    if RUN_HELLO_WORLD {
        println!("--- hello_world ---");
        hello_world::run();
        println!();
    }

    if RUN_DATA_TYPES {
        println!("--- data_types ---");
        data_types::run();
        println!();
    }
    
    if RUN_OWNERSHIP {
        println!("--- ownership ---");
        ownership::run();
        println!();
    }
}
