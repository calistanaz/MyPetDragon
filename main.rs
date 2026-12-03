use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------
// Dragon Pet: a tiny terminal pet game for Rust beginners.
//
// Concepts you'll see here:
//   struct / impl   - bundling data and behaviour together
//   enum + match    - modelling "one of several things"
//   Vec, String     - growing lists and owned text
//   loops + input   - reading from the keyboard
//   a simple random number generator (no crates needed!)
// ---------------------------------------------------------------

/// The stages of a dragon's life.
enum Stage {
    Egg,
    Hatchling,
    Drake,
    Elder,
}

/// Everything the dragon "is" lives in this struct.
struct Dragon {
    name: String,
    hunger: i32,    // 0 = full, 100 = starving
    energy: i32,    // 0 = exhausted, 100 = fully rested
    happiness: i32, // 0 = grumpy, 100 = delighted
    age: u32,       // counts turns
    hoard: Vec<String>, // treasures found while playing
}

/// A tiny random number generator (xorshift) so we don't need any crates.
struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;
        Rng(nanos | 1) // make sure it's never zero
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A random number from 0 up to (but not including) `max`.
    fn below(&mut self, max: usize) -> usize {
        (self.next() % max as u64) as usize
    }
}

impl Dragon {
    fn new(name: &str) -> Self {
        Dragon {
            name: name.to_string(),
            hunger: 40,
            energy: 80,
            happiness: 60,
            age: 0,
            hoard: Vec::new(),
        }
    }

    fn stage(&self) -> Stage {
        match self.age {
            0..=2 => Stage::Egg,
            3..=9 => Stage::Hatchling,
            10..=24 => Stage::Drake,
            _ => Stage::Elder,
        }
    }

    fn stage_name(&self) -> &str {
        match self.stage() {
            Stage::Egg => "Egg",
            Stage::Hatchling => "Hatchling",
            Stage::Drake => "Drake",
            Stage::Elder => "Elder Dragon",
        }
    }

    /// ASCII art changes with the stage and the mood!
    fn art(&self) -> String {
        let sleepy = self.energy < 25;
        let hungry = self.hunger > 70;
        let eyes = if sleepy {
            "-.-"
        } else if hungry {
            "o.O"
        } else if self.happiness > 70 {
            "^.^"
        } else {
            "o.o"
        };

        match self.stage() {
            Stage::Egg => String::from(
                "      ___\n     /   \\\n    | . . |\n     \\___/\n   (something is stirring...)",
            ),
            Stage::Hatchling => format!(
                "      /\\_/\\\n     ( {} )   ~\n      > v <  /\n     /|   |\\\n    (_|___|_)",
                eyes
            ),
            Stage::Drake => format!(
                "        __====-_  _-====__\n      _--^^^#####//      \\\\#####^^^--_\n   _-^##########// ( {} ) \\\\##########^-_\n  -############//  |\\^^/|  \\\\############-\n            ~~~~ \\\\/ \\\\/ ~~~~",
                eyes
            ),
            Stage::Elder => format!(
                "     /\\                 /\\\n    /  \\_____   {}   ____/  \\\n   /  /  ___ \\ (\\_/) / ___  \\  \\\n  /__/__/   \\_\\(___)/_/   \\__\\__\\\n      ~ ancient and wise ~",
                eyes
            ),
        }
    }

    fn mood(&self) -> &str {
        if self.hunger > 85 {
            "STARVING!"
        } else if self.energy < 15 {
            "exhausted"
        } else if self.happiness > 80 {
            "ecstatic"
        } else if self.happiness > 50 {
            "content"
        } else if self.happiness > 25 {
            "grumpy"
        } else {
            "miserable"
        }
    }

    /// Keep every stat between 0 and 100.
    fn clamp_stats(&mut self) {
        self.hunger = self.hunger.clamp(0, 100);
        self.energy = self.energy.clamp(0, 100);
        self.happiness = self.happiness.clamp(0, 100);
    }

    /// Time passes after every action.
    fn tick(&mut self) {
        self.age += 1;
        self.hunger += 6;
        self.energy -= 4;
        if self.hunger > 80 {
            self.happiness -= 8;
        }
        self.clamp_stats();
    }

    fn is_alive(&self) -> bool {
        // A dragon that is starving AND utterly miserable runs away.
        !(self.hunger >= 100 && self.happiness <= 0)
    }

    fn feed(&mut self, rng: &mut Rng) {
        let snacks = [
            ("a roasted chicken", 25),
            ("a barrel of spicy chili", 30),
            ("three suspiciously glowing mushrooms", 15),
            ("a knight's abandoned lunch", 20),
            ("a mountain of marshmallows", 18),
        ];
        let (food, amount) = snacks[rng.below(snacks.len())];
        self.hunger -= amount;
        self.happiness += 5;
        println!("{} gobbles down {}. Nom!", self.name, food);
    }

    fn play(&mut self, rng: &mut Rng) {
        if self.energy < 15 {
            println!("{} is too tired to play. Let it sleep!", self.name);
            return;
        }
        self.energy -= 12;
        self.happiness += 15;
        self.hunger += 5;

        // Sometimes the dragon digs up treasure while playing.
        let treasures = [
            "a shiny gold coin",
            "a rusty crown",
            "a ruby the size of an egg",
            "a mysterious scroll",
            "a single mismatched sock",
            "a tiny silver sword",
            "a diamond-studded spoon",
        ];
        println!("{} chases its own tail and breathes little sparks!", self.name);
        if rng.below(100) < 45 {
            let found = treasures[rng.below(treasures.len())];
            println!("  It dug up {}! Added to the hoard.", found);
            self.hoard.push(found.to_string());
            self.happiness += 5;
        }
    }

    fn sleep(&mut self) {
        self.energy += 40;
        self.hunger += 8;
        println!("{} curls up and snores. Little smoke rings float up. Zzz...", self.name);
    }

    fn sing(&mut self, rng: &mut Rng) {
        let songs = [
            "a lullaby about cheese",
            "a heroic ballad (it is mostly roaring)",
            "a song about how great treasure is",
            "off-key opera",
        ];
        let song = songs[rng.below(songs.len())];
        self.happiness += 10;
        self.energy -= 3;
        println!("You sing {} to {}. It tilts its head and purrs.", song, self.name);
    }

    fn show_hoard(&self) {
        if self.hoard.is_empty() {
            println!("The hoard is empty. Play with {} to find treasure!", self.name);
        } else {
            println!("{}'s hoard ({} items):", self.name, self.hoard.len());
            for (i, item) in self.hoard.iter().enumerate() {
                println!("  {}. {}", i + 1, item);
            }
        }
    }
}

/// Draws a little bar like [########--]
fn bar(value: i32) -> String {
    let filled = (value / 10) as usize;
    format!("[{}{}] {:>3}", "#".repeat(filled), "-".repeat(10 - filled), value)
}

fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    // read_line returns 0 bytes when input is closed (e.g. Ctrl-D)
    let bytes = io::stdin().read_line(&mut input).unwrap_or(0);
    if bytes == 0 {
        return String::from("q");
    }
    input.trim().to_lowercase()
}

fn show_status(d: &Dragon) {
    println!();
    println!("{}", d.art());
    println!();
    println!("  {} the {}   (age {} turns, feeling {})", d.name, d.stage_name(), d.age, d.mood());
    println!("  Hunger    {}", bar(d.hunger));
    println!("  Energy    {}", bar(d.energy));
    println!("  Happiness {}", bar(d.happiness));
    println!("  Treasures {}", d.hoard.len());
}

fn main() {
    let mut rng = Rng::new();

    println!("=====================================");
    println!("        DRAGON PET  (in Rust!)       ");
    println!("=====================================");
    println!("You found a warm, rumbling egg in a cave.");
    let mut name = read_line("What will you name your dragon? ");
    if name.is_empty() {
        name = String::from("Ember");
    }
    // Capitalise the first letter
    let mut chars = name.chars();
    let name: String = match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::from("Ember"),
    };

    let mut dragon = Dragon::new(&name);
    println!("\nWelcome, {}! Take good care of it.", dragon.name);

    loop {
        show_status(&dragon);
        println!();
        println!("  [f]eed   [p]lay   [s]leep   [t] sing   [h]oard   [q]uit");
        let choice = read_line("What do you do? > ");
        println!();

        match choice.as_str() {
            "f" | "feed" => dragon.feed(&mut rng),
            "p" | "play" => dragon.play(&mut rng),
            "s" | "sleep" => dragon.sleep(),
            "t" | "sing" => dragon.sing(&mut rng),
            "h" | "hoard" => {
                dragon.show_hoard();
                continue; // looking doesn't use up a turn
            }
            "q" | "quit" => {
                println!("You wave goodbye. {} will be waiting in the cave...", dragon.name);
                break;
            }
            _ => {
                println!("{} blinks at you, confused. (Try f, p, s, t, h or q)", dragon.name);
                continue;
            }
        }

        let old_stage = dragon.stage_name().to_string();
        dragon.clamp_stats();
        dragon.tick();

        if dragon.stage_name() != old_stage {
            println!("\n*** {} evolved into a {}! ***", dragon.name, dragon.stage_name());
        }

        if !dragon.is_alive() {
            println!("\n{} got so hungry and sad that it flew off into the night.", dragon.name);
            println!("It was {} turns old and left behind {} treasures.", dragon.age, dragon.hoard.len());
            println!("Game over. Maybe next time, feed your dragon!");
            break;
        }
    }
}
