
use std::{io, println};

use rubiks_cube_solver::{cube::{Cube, algs::Algorithm}, solver::blind::find_blind_solution};



fn main() -> io::Result<()> {
    let mut cube = Cube::new_solved();
    let mut rng = rand::rng();
    let scramble = Algorithm::new_random(&mut rng, 20);
    println!("Scramble: {}", scramble);
    cube.apply_algorithm(&scramble);
    println!("{}", cube);

    println!("{}", find_blind_solution(&cube));

    Ok(())
}
