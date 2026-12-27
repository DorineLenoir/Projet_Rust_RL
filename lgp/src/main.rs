//const MAX_STEPS:usize=200; //nombre maximum de step par épisode
//const MASK_60_BITS: u64 = (1u64 << 60) - 1;

use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};

fn main() {
    let seed = 1;
    let mut rng = PCGRng::seed(seed);
    let mut env = CartPole::default();
    let mut total_reward = 0.0;

    loop {
        let action = (rng.next_u32() % 4) as f32;
        let (_, reward, done) = env.step(action, &mut rng);

        total_reward += reward;
        if done {
            break;
        }
    }

    println!("Total reward: {}", total_reward)
}
