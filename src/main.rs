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

/// # Panics
///
/// May panic if puzzle cannot be generated
pub fn wsbt() {

    let words = [
        "OAK", "HICKORY", "MAPLE", "SASSAFRAS", "DOGWOOD", "MAGNOLIA", "WILLOW", "PINE", "SPRUCE", "CEDAR", "BEECH", "ELM", "ASH", "POPLAR", "SYCAMORE", "JUNIPER", "HOLLY", "SUMAC", "VIBURNUM", "CROSSVINE", "GOLDENROD", "ASTER", "MILKWEED", "BLAZINGSTAR", "CONEFLOWER", "BEEBALM", "JOEPYEWEED", "TRILLIUM", "FERN", "MOSS"
    ];

//    let words = [
//        "OAK", "HICKORY", "MAPLE", "SASSAFRAS", "DOGWOOD" 
//    ];
    let ws = WordSearch::new(&words);
    let (puzzle, solution) = ws.generate_puzzle(14).expect("Unable to generate puzzle");
    let _ = run(puzzle, solution);
    
}

fn main() {
    wsbt();
}
