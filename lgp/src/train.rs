use env::pcgrng::PCGRng;
use crate::{evaluation::evaluation_prog, evolution::new_population, selection::selection_main};
use rand::RngExt;


pub fn train(seed:u64,size:usize,generations:usize,survival:f64,prob_flip:f64)->(Vec<f64>,u64){
    
    let mut rng=PCGRng::seed(seed);

    let mut history=Vec::new();
    let mut population:Vec<u64>=Vec::new();
    for _ in 0..size{
        population.push(rng.random());
    }

    for _ in 0..generations{
        let mut scores: Vec<(u64,f64)>=Vec::new();
        let mut best_score=0.0;
        

        for &program in &population{
            let score=evaluation_prog(program,&mut rng) as f64;
            if score>best_score{
                best_score=score;
            }
            scores.push((program,score));
        }
        history.push(best_score);

        //garder les meilleurs
        let survivors=selection_main(&scores,survival);

        // créer nouvelle génération
        population =new_population(&survivors,size,prob_flip,&mut rng);
}

(history,population[0])
}