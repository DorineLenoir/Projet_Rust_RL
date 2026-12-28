use crate::{evaluation::evaluation_prog, evolution::new_population, selection::selection_main};
use env::pcgrng::PCGRng;
use rand::RngExt;

pub fn train(
    seed: u64,
    size: usize,
    generations: usize,
    survival: f64,
    prob_flip: f64,
) -> (Vec<f64>, u64) {
    assert!(size > 0, "train requires size > 0");

    let mut rng = PCGRng::seed(seed);

    let mut history = Vec::new();
    let mut population: Vec<u64> = Vec::new();
    for _ in 0..size {
        population.push(rng.random());
    }

    for _ in 0..generations {
        let mut scores: Vec<(u64, f64)> = Vec::new();
        let mut best_score = 0.0;

        for &program in &population {
            let score = evaluation_prog(program, &mut rng) as f64;
            if score > best_score {
                best_score = score;
            }
            scores.push((program, score));
        }
        history.push(best_score);

        //garder les meilleurs
        let survivors = selection_main(&scores, survival);

        // créer nouvelle génération
        population = new_population(&survivors, size, prob_flip, &mut rng);
    }

    (history, population[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn train_deterministe_meme_graine() {
        let seed: u64 = 42;
        let size: usize = 10;
        let generations: usize = 5;
        let survival: f64 = 0.2;
        let prob_flip: f64 = 0.02;

        let (history1, best1) = train(seed, size, generations, survival, prob_flip);
        let (history2, best2) = train(seed, size, generations, survival, prob_flip);

        assert_eq!(history1, history2);
        assert_eq!(best1, best2);
        assert_eq!(history1.len(), generations);
    }

    #[test]
    #[should_panic(expected = "train requires size > 0")]
    fn train_refuse_une_population_vide() {
        train(42, 0, 5, 0.2, 0.02);
    }

    #[test]
    fn train_sans_generation_retourne_le_premier_programme_initial() {
        let seed: u64 = 42;
        let mut rng = PCGRng::seed(seed);
        let expected = rng.random();

        let (history, best) = train(seed, 10, 0, 0.2, 0.02);

        assert!(history.is_empty());
        assert_eq!(best, expected);
    }

    #[test]
    fn train_depend_de_la_graine() {
        let (history1, best1) = train(42, 10, 0, 0.2, 0.02);
        let (history2, best2) = train(43, 10, 0, 0.2, 0.02);

        assert_ne!((history1, best1), (history2, best2));
    }
}
