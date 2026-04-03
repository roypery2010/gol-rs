use sdl2;
use rand::prelude::*; // Imports the rng() function and Rng trait
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::video::WindowSurfaceRef;
use std::time::Duration;
use std::thread;
use sdl2::event::Event;

fn draw_cell(screen_surface: &mut WindowSurfaceRef, cell_width: i32, i: i32, j: i32, alive: bool){
    let color = if alive { Color::RGB(255, 255, 255) } else { Color::RGB(0, 0, 0) };
    let w: i32 = cell_width - 2;
    let rect = Rect::new(j * cell_width, i * cell_width, w.try_into().unwrap(), w.try_into().unwrap());
    let _ = screen_surface.fill_rect(rect, color);
}

fn draw_grid(screen_surface: &mut WindowSurfaceRef, cell_width: i32, rows: i32, cols: i32){
    let w: i32 = cell_width - 2 as i32;
    for i in 0..rows {
        for j in 0..cols {
            let rect = Rect::new(j * cell_width, i * cell_width, w.try_into().unwrap(), w.try_into().unwrap());
            let _ = screen_surface.fill_rect(rect, Color::RGB(47, 47, 47));
        }
    }
}

struct Universe {
    width: usize,
    height: usize,
    cells: Vec<Vec<bool>>,
}

impl Universe {
    fn new(width: usize, height: usize) -> Self {
        let mut rng = rand::rng(); 
        
        // Create rows, each containing a vector of random booleans
        let cells = (0..height)
            .map(|_| {
                (0..width)
                    .map(|_| rng.random_bool(0.5)) // 50% chance of being true
                    .collect()
            })
            .collect();

        Universe { width, height, cells }
    }
    pub fn update(&mut self) {
        // 1. Create a buffer for the next generation
        let mut next_gen = self.cells.clone();

        for row in 0..self.height {
            for col in 0..self.width {
                // 2. Count neighbors for the current cell
                let neighbors = self.count_neighbors(row, col);
                let is_alive = self.cells[row][col];

                // 3. Apply the 3 Rules of Life
                let next_state = match (is_alive, neighbors) {
                    // Rule 1 & 2: Survival or Death by over/underpopulation
                    (true, 2) | (true, 3) => true,
                    (true, _)            => false,
                    // Rule 3: Birth
                    (false, 3)           => true,
                    // Otherwise, stay dead
                    (false, _)           => false,
                };

                next_gen[row][col] = next_state;
            }
        }

        // 4. Replace the old grid with the new one
        self.cells = next_gen;
    }

    pub fn count_neighbors(&self, row: usize, col: usize) -> u8 {
        let mut count = 0;

        // Check rows from (row - 1) to (row + 1)
        for delta_row in [-1, 0, 1] {
            for delta_col in [-1, 0, 1] {
                // Skip the cell itself
                if delta_row == 0 && delta_col == 0 {
                    continue;
                }

                // Use checked math or casting to avoid crashes on row 0
                let neighbor_row = row as i32 + delta_row;
                let neighbor_col = col as i32 + delta_col;

                // Safely check bounds: if neighbor_row < 0, .get() handles it
                if neighbor_row >= 0 && neighbor_col >= 0 {
                    if let Some(row_vec) = self.cells.get(neighbor_row as usize) {
                        if let Some(&true) = row_vec.get(neighbor_col as usize) {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }
}

fn draw_universe(universe: &Universe, screen_surface: &mut WindowSurfaceRef, cell_width: i32) -> Result<(), String> {
    for y in 0..universe.height {
        for x in 0..universe.width {
            if universe.cells[y][x] {
                let alive: bool = universe.cells[y][x];
                draw_cell(screen_surface, cell_width, x.try_into().unwrap(), y.try_into().unwrap(), alive);
            }
        }
    }
    Ok(())
}


fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    // 1. You MUST initialize the EventPump
    let mut event_pump = sdl_context.event_pump()?;
    let width: u32 = 900;
    let height: u32 = 600;
    let cell_width: i32 = 30;
    let rows: i32 = height as i32 / cell_width;
    let cols: i32 = width as i32 / cell_width;


    let window = video_subsystem
        .window("Conway's Game of Life", width, height)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    // 2. Pass the reference to the event_pump here
    let mut screen_surface = window.surface(&event_pump).map_err(|e| e.to_string())?;

    // Perform your surface operations...
    screen_surface.fill_rect(None, sdl2::pixels::Color::RGB(0, 0, 255))?;

    draw_grid(&mut screen_surface, cell_width, rows, cols);
    let mut universe = Universe::new(rows as usize, cols as usize);
    let _ = draw_universe(&universe, &mut screen_surface, cell_width);

    // 3. Apply the changes to the window
    screen_surface.finish().map_err(|e| e.to_string())?;

    let timer_subsystem = sdl_context.timer()?;

    'running: loop {
        // 1. Handle Events FIRST (Mutates event_pump)
        for event in event_pump.poll_iter() {
            match event {
                sdl2::event::Event::Quit { .. } => break 'running,
                _ => {}
            }
        }

        // 2. Update your data
        universe.update();

        // 3. Render LAST (Borrows event_pump immutably)
        // By creating the surface here, the borrow starts AFTER poll_iter is done
        let mut screen_surface = window.surface(&event_pump).map_err(|e| e.to_string())?;
        
        // Clear background
        screen_surface.fill_rect(None, sdl2::pixels::Color::RGB(0, 0, 0))?;
        
        // Draw the grid
        let _ = draw_universe(&universe, &mut screen_surface, cell_width);
        
        // .finish() destroys screen_surface, ENDING the borrow of event_pump
        screen_surface.finish().map_err(|e| e.to_string())?;

        // 4. Cap the speed
        std::thread::sleep(std::time::Duration::from_millis(100));
    }


    // ... window and surface setup ...

    // 2. Use it to delay
    timer_subsystem.delay(5000); // Delay for 1000ms

    Ok(())
}
