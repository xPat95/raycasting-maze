mod maze;

use maze::Maze;

fn main() -> Result<(), String> {
    let maze = Maze::load_from_file("assets/laberinto.txt")?;

    println!("Laberinto cargado: {}x{}", maze.width, maze.height);
    println!("Inicio del jugador: {:?}", maze.player_start);
    println!("Meta: {:?}", maze.goal);
    println!("Tipos de pared encontrados: {:?}", maze.wall_types());

    Ok(())
}
