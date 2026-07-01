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

fn show_grid(grid: &Grid) {
    println!();
    for row in grid.grid().iter() {
        for l in row.iter() {
            if let Some(l) = l {
                print!("{} ", l);
            } else {
                print!("  ");
            }
        }
        println!();
    }

}

fn show_grid_and_solution(grid: &Grid, solution: &Grid) {
    println!();
    for (grow, srow) in grid.grid().iter().zip(solution.grid().iter()) {
        for l in grow.iter() {
            if let Some(l) = l {
                print!("{} ", l);
            } else {
                print!("  ");
            }
        }

        print!("   ");
        for l in srow.iter() {
            if let Some(l) = l {
                print!("{} ", l);
            } else {
                print!("  ");
            }
        }
        println!();
    }

}







pub fn wsbt() {

    let words = [
        "OAK", "HICKORY", "MAPLE", "SASSAFRAS", "DOGWOOD", "MAGNOLIA", "WILLOW", "PINE", "SPRUCE", "CEDAR", "BEECH", "ELM", "ASH", "POPLAR", "SYCAMORE", "JUNIPER", "HOLLY", "SUMAC", "VIBURNUM", "CROSSVINE", "GOLDENROD", "ASTER", "MILKWEED", "BLAZINGSTAR", "CONEFLOWER", "BEEBALM", "JOEPYEWEED", "TRILLIUM", "FERN", "MOSS"
    ];

//    let words = [
//        "OAK", "HICKORY", "MAPLE", "SASSAFRAS", "DOGWOOD" 
//    ];
    let ws = WordSearch::new(&words);
    let (puzzle, solution) = ws.generate_puzzle(14).unwrap();
    run(puzzle, solution);
    
}

fn main() {
    wsbt();
}
