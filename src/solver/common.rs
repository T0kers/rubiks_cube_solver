use std::io::Write;

use crate::{cube::{Cube, algs::{Algorithm, Turn, Twist}}, solver::kociemba::GroupInfo};

#[derive(PartialEq, Eq, Copy, Clone)]
enum DfsResult {
    Found, Excess(usize)
}


/// Uses `dfs` to solve the cube, if `dfs` does not find a solution within the bound, then the bound is updated to the value returned in `DfsResult::Excess`.
pub fn group_solver(cube: &mut Cube, g_info: &GroupInfo) -> Algorithm {
    let mut bound = (g_info.heuristic)(cube);
    let mut solution = vec![];
    print!("Checking bound: ");
    loop {
        print!("{}, ", bound);
        std::io::stdout().flush().unwrap();
        let result = dfs(cube, 0, bound, None, g_info, &mut solution);
        match result {
            DfsResult::Found => {
                solution.reverse();
                return Algorithm::new(solution);
            }
            DfsResult::Excess(v) => {
                bound = v
            }
        }
    }
}

/// Depth first search to get cube into criteria specified by `g_info`
/// 
/// The search is optimzed by using a heuristic to give a lower bound of the amount of the cost needed to solve the cube from the current state the cube is in.
/// Costs is meassured in twists needed to solve the cube.
/// 
/// If no solution can be found within the bound, then the function returns the minimum value the bound has to be updated to in a `DfsResult::Excess` object, so that solutions might be possible.
/// This new bound is estimated by the heuristic.
fn dfs(cube: &mut Cube, current_cost: usize, bound: usize, prev_turn: Option<Turn>, g_info: &GroupInfo, rev_solution: &mut Vec<Twist>) -> DfsResult {
    let total_cost_estimate = current_cost + (g_info.heuristic)(cube);
    if total_cost_estimate > bound {
        return DfsResult::Excess(total_cost_estimate);
    }

    if (g_info.check)(cube) {
        return DfsResult::Found;
    }

    let mut min_excess = usize::MAX;
    for twist in g_info.allowed_moves(prev_turn) {
        cube.twist(twist);
        let t = dfs(cube, current_cost + 1, bound, Some(twist.turn), g_info, rev_solution);

        match t {
            DfsResult::Found => {
                rev_solution.push(twist);
                return DfsResult::Found;
            }
            DfsResult::Excess(v) => {
                min_excess = std::cmp::min(min_excess, v);
            }
        }

        cube.twist(twist.inverse());
    }
    return DfsResult::Excess(min_excess)
}
