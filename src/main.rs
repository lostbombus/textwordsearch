mod grid;
mod wordsearch;
mod wsgen;
mod span;
mod events;
mod tui;
mod wswidget;

use crate::wordsearch::WordSearch;
use crate::grid::Grid;
use crate::tui::run;






pub fn wsbt() {

    let words = [
        "OAK", "HICKORY", "MAPLE", "SASSAFRAS", "DOGWOOD", "MAGNOLIA", "WILLOW", "PINE", "SPRUCE", "CEDAR", "BEECH", "ELM", "ASH", "POPLAR", "SYCAMORE", "JUNIPER", "HOLLY", "SUMAC", "VIBURNUM", "CROSSVINE", "GOLDENROD", "ASTER", "MILKWEED", "BLAZINGSTAR", "CONEFLOWER", "BEEBALM", "JOEPYEWEED", "TRILLIUM", "FERN", "MOSS"
    ];

//    let words = [
//        "OAK", "HICKORY", "MAPLE", "SASSAFRAS", "DOGWOOD" 
//    ];
    let ws = WordSearch::new(&words);
    if let Ok((puzzle, solution)) = ws.generate_puzzle(14) {
        let _ = run(puzzle, solution);
    } else {
        eprintln!("Failed to generate puzzle!");
    }
    
}

fn main() {
    wsbt();
}
