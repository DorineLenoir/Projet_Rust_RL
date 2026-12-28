//const MAX_STEPS:usize=200; //nombre maximum de step par épisode
//const MASK_60_BITS: u64 = (1u64 << 60) - 1;

use env::pcgrng::PCGRng;
use prog64::{evaluation::evaluation_prog, train::train};

const SEED:u64=42;
const SIZE:usize=100;
const GENERATIONS:usize=100;
const SURVIVAL:f64=0.2;
const PROB_FLIP:f64=0.02;


fn main() {
    let (history,best)=train(SEED,SIZE,GENERATIONS,SURVIVAL,PROB_FLIP);
    for (generation,score) in history.iter().enumerate(){
            println!("Generation {generation} : best score {score}");

    }
    let mut rng=PCGRng::seed(SEED);
    let mut total=0.0;
    for _ in 0..100{
        total+=evaluation_prog(best,&mut rng);
    }
    println!("average over 100 episodes : {}", total / 100.0);

    
    

    //loop {
      //  let action = (rng.next_u32() % 4) as f32;
     //   let (_, reward, done) = env.step(action, &mut rng);

     //   total_reward += reward;
     //   if done {
         //   break;
      //  }
 //   }

//    println!("Total reward: {}", total_reward)
}
