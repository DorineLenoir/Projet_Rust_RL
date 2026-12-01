pub mod decod;
pub mod interpret;
pub mod selection;
const MAX_STEPS:usize=200; //nombre maximum de step par épisode
const MASK_60_BITS: u64 = (1u64 << 60) - 1;

use env::{cartpole::CartPole, Environment, pcgrng::PCGRng};
use interpret::Interpreter;

/// Joue un épisode complet avec un programme (trame de 60 bits) et retourne la récompense totale.
fn run_episode(program: u64, rng: &mut PCGRng) -> f32 {

    let mut env = CartPole::default();
    // Reset the environment to its initial state
    let mut total_reward = 0.0;

    // démarrer l'épisode 
    let mut observation=env.reset(rng);

    // à chaque pas on crée un interpeteur 

    for _ in 0..MAX_STEPS {
        // Nouvel interpréteur à chaque step entrées = observation et les registres sont init à 0
        let mut interp = Interpreter::new(observation);
        let output = interp.run(program);

// convertir la sortie en action et faire avancer l'environement 

        let (new_obs, reward, done) = env.step(output, rng);
        observation=new_obs;

        total_reward += reward;

        if done {
            break;
        }
    }
   
    total_reward
}

fn main() {
    // Création de l'envrionnement 

    // Initialize the random number generator and the environment
    let seed = 1;
    // Create a new PCGRng with the given seed
    let mut rng = PCGRng::seed(seed);

    // juste un test qui génère un trame au pif
    let random_program:u64= (((rng.next_u32() as u64) << 32) | (rng.next_u32() as u64)) & MASK_60_BITS;

    let total_reward=run_episode(random_program, &mut rng);
    println!("Total reward : {}",total_reward);
}

// Commence le loop
 //   loop {
     //     let action = (rng.next_u32() % 4) as f32; // Generate a random action between 0 and 3
        //  let (_, reward, done) = env.step(action, &mut rng); // Take a step in the environment with the chosen action

        // Accumulate the reward received from the environment
        //  total_reward += reward;
        // Check if the episode is done (i.e., the pole has fallen or the cart has moved out of bounds)
         // if done {
            //  break;
       //   }
