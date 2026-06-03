mod grid;
mod wordsearch;


use crate::wordsearch::WordSearch;
use crate::grid::Grid;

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
        "film", "cinema", "movie", "actor",
        "prop", "emmy", "plot", "script"
    ];
    let ws = WordSearch::new(&words);
    let (grid,solution) = ws.generate_grid_with_solution(10).unwrap();
    show_grid_and_solution(&grid, &solution);
    for w in words {
        println!("{}", w);
    }

    let words = [
        "OAK", "HICKORY", "MAPLE", "SASSAFRAS", "DOGWOOD", "MAGNOLIA", "WILLOW", "PINE", "SPRUCE", "CEDAR", "BEECH", "ELM", "ASH", "POPLAR", "SYCAMORE", "JUNIPER", "HOLLY", "SUMAC", "VIBURNUM", "CROSSVINE", "GOLDENROD", "ASTER", "MILKWEED", "BLAZINGSTAR", "CONEFLOWER", "BEEBALM", "JOEPYEWEED", "TRILLIUM", "FERN", "MOSS"
    ];
    let ws = WordSearch::new(&words);
    let (grid,solution) = ws.generate_grid_with_solution(11).unwrap();
    show_grid_and_solution(&grid, &solution);
//    show_grid(&grid);
    for w in words {
        println!("{}", w);
    }
}

fn main() {
    wsbt();
}
