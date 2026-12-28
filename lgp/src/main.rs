//const MAX_STEPS:usize=200; //nombre maximum de step par épisode
//const MASK_60_BITS: u64 = (1u64 << 60) - 1;

use env::pcgrng::PCGRng;
use prog64::{evaluation::evaluation_prog, evolution::new_population, selection::selection_main};
use rand::RngExt;

const SEED:u64=42;
const SIZE:usize=100;
const GENERATIONS:usize=100;
const SURVIVAL:f64=0.2;
const PROB_FLIP:f64=0.02;


fn main() {
    
    let mut rng=PCGRng::seed(SEED);

    let mut population:Vec<u64>=Vec::new();
    for _ in 0..SIZE{
        population.push(rng.random());
    }

    for generation in 0..GENERATIONS{
        let mut scores: Vec<(u64,f64)>=Vec::new();
        let mut best_score=0.0;
        for &program in &population{
            let score=evaluation_prog(program,&mut rng) as f64;
            if score>best_score{
                best_score=score;
            }
            scores.push((program,score));
        }
        println!("Generation {generation} : best score {best_score}");

        //garder les meilleurs
        let survivors=selection_main(&scores,SURVIVAL);

        // créer nouvelle génération
        population =new_population(&survivors,SIZE,PROB_FLIP,&mut rng);

    }
    let best=population[0];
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
