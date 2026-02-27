use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::{Write};
use console::Term;
use std::io::stdout;

fn clear_screen() -> Result<(), Box<dyn std::error::Error>> {
    let term = Term::stdout();
    term.clear_screen()?;
    term.move_cursor_to(0, 0)?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Cursored,
    X,
    O,
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Cell::Empty => write!(f, " "),
            Cell::Cursored => write!(f, "@"),
            Cell::X => write!(f, "X"),
            Cell::O => write!(f, "O"),
        }
    }
}

struct Field {
    field: [[Cell; 3]; 3],
}

impl Field {
    fn new() -> Self {
        Self {
            field: [[Cell::Empty; 3]; 3],
        }
    }

    fn get(&self, row: usize, col: usize) -> Option<Cell> {
        if row < 3 && col < 3 {
             Some(self.field[row][col])
        } else {
            None
        }
    }

    fn set(&mut self, row: usize, col: usize, value: Cell) -> Result<(), String> {
        if row < 3 && col < 3 {
            self.field[row][col] = value;
            Ok(())
        } else {
            Err(format!("еблан? вот это говно вне поля ({}, {})!", row, col))
        }
    }

    fn check_winner(&self) -> Option<Cell> {
        for i in 0..3 {
            if self.field[i][0] == self.field[i][1] &&
               self.field[i][1] == self.field[i][2] &&
               self.field[i][0] != Cell::Empty &&
               self.field[i][0] != Cell::Cursored {
                return Some(self.field[i][0]);
            }
        }
        for j in 0..3 {
            if self.field[0][j] == self.field[1][j] &&
               self.field[1][j] == self.field[2][j] &&
               self.field[0][j] != Cell::Empty &&
               self.field[0][j] != Cell::Cursored {
                return Some(self.field[0][j]);
            }
        }
        if self.field[0][0] == self.field[1][1] &&
           self.field[1][1] == self.field[2][2] &&
           self.field[0][0] != Cell::Empty &&
           self.field[0][0] != Cell::Cursored {
            return Some(self.field[0][0]);
        }
        if self.field[0][2] == self.field[1][1] &&
           self.field[1][1] == self.field[2][0] &&
           self.field[0][2] != Cell::Empty &&
           self.field[0][2] != Cell::Cursored {
            return Some(self.field[0][2]);
        }
        None
    }

    fn is_full(&self) -> bool {
        for i in 0..3 {
            for j in 0..3 {
                if self.field[i][j] == Cell::Empty || self.field[i][j] == Cell::Cursored {
                    return false;
                }
            }
        }
        true
    }

    fn display(&self) -> Result<(), Box<dyn std::error::Error>> {
        clear_screen()?;
        println!("GNU БАРАНКИ ГНУ НАХУ\r");
        for i in 0..3 {
            for j in 0..3 {
                print!("|{}", self.get(i, j).unwrap());
            }
            print!("|");
            println!("\r");
        }
        if let Some(winner) = self.check_winner() {
            match winner {
                Cell::X => println!("\rИГРОК X ПОБЕДИЛ! НАХ!\r"),
                Cell::O => println!("\rИГРОК O ПОБЕДИЛ! БЛЯ!\r"),
                _ => {}
            }
            stdout().flush()?;
            std::thread::sleep(std::time::Duration::from_secs(2));
            std::process::exit(0);
        } else if self.is_full() {
            println!("\rНИЧЬЯ! ЛОХИ!\r");
            stdout().flush()?;
            std::thread::sleep(std::time::Duration::from_secs(2));
            std::process::exit(0);
        }
        stdout().flush()?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut field = Field::new();
    let mut xy_now: (usize, usize) = (0, 0);
    let mut last_cell_value = Cell::Empty;
    field.set(xy_now.0, xy_now.1, Cell::Cursored)?;
    field.display()?;
    let mut queue_x: bool = true;

    loop {
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Up => {
                    if xy_now.0 > 0 {
                        field.set(xy_now.0, xy_now.1, last_cell_value)?;
                        xy_now.0 -= 1;
                        last_cell_value = field.get(xy_now.0, xy_now.1).unwrap();
                        field.set(xy_now.0, xy_now.1, Cell::Cursored)?;
                    }
                },
                KeyCode::Down => {
                    if xy_now.0 < 2 {
                        field.set(xy_now.0, xy_now.1, last_cell_value)?;
                        xy_now.0 += 1;
                        last_cell_value = field.get(xy_now.0, xy_now.1).unwrap();
                        field.set(xy_now.0, xy_now.1, Cell::Cursored)?;
                    }
                },
                KeyCode::Left => {
                    if xy_now.1 > 0 {
                        field.set(xy_now.0, xy_now.1, last_cell_value)?;
                        xy_now.1 -= 1;
                        last_cell_value = field.get(xy_now.0, xy_now.1).unwrap();
                        field.set(xy_now.0, xy_now.1, Cell::Cursored)?;
                    }
                },
                KeyCode::Right => {
                    if xy_now.1 < 2 {
                        field.set(xy_now.0, xy_now.1, last_cell_value)?;
                        xy_now.1 += 1;
                        last_cell_value = field.get(xy_now.0, xy_now.1).unwrap();
                        field.set(xy_now.0, xy_now.1, Cell::Cursored)?;
                    }
                },
                KeyCode::Char(' ') => {
                    let current = field.get(xy_now.0, xy_now.1).unwrap();
                    if current != Cell::X && current != Cell::O {
                        if queue_x {
                            field.set(xy_now.0, xy_now.1, Cell::X)?;
                            last_cell_value = Cell::X;
                        } else {
                            field.set(xy_now.0, xy_now.1, Cell::O)?;
                            last_cell_value = Cell::O;
                        }
                        queue_x = !queue_x;
                        if field.check_winner().is_some() || field.is_full() {
                            field.display()?;
                        }
                        field.set(xy_now.0, xy_now.1, Cell::Cursored)?;
                    }
                },
                _ => {}
            }
            field.display()?;
        }
    }

    disable_raw_mode()?;
    Ok(())
}
