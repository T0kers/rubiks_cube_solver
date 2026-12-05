
use std::{io, println};

use rubiks_cube_solver::{cube::{Cube, algs::Algorithm}, solver::blind::{find_blind_edge_solution, find_blind_corner_solution}};



fn main() -> io::Result<()> {
    let mut cube = Cube::new_solved();
    let mut rng = rand::rng();
    let scramble = Algorithm::new_random(&mut rng, 20);
    // let scramble = Algorithm::from_str("D' F' L2 F R2 B D2 B' U' L2 D2 L' B D2 F2 D R2 D L2 U'");
    // let scramble = Algorithm::from_str("F2 D' F2 R F2 U2 R2 F D F2 L U' D B' U2 L' D' F2 R' D2");
    // let scramble = Algorithm::from_str("U R2 F B R B2 R U2 L B2 R U' D' R2 F R' L B2 U2 F2");
    // let scramble = Algorithm::from_str("B' L U2 D' F R' F2 U L2 F B2 U F' U B' L D2 F B2 D'");
    println!("Scramble: {}", scramble);
    cube.apply_algorithm(&scramble);
    println!("{}", cube);

    println!("{}", find_blind_corner_solution(&cube));
    println!("{}", find_blind_edge_solution(&cube));

    Ok(())
}
