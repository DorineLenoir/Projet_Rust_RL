//! Sortie (R0) | Action | Force CartPole
//! > 0.0       | +1.0   | +force_mag (droite)
//! <= 0.0      | -1.0   | -force_mag (gauche)
//! NaN         | -1.0   | -force_mag (gauche)
//!
//! L'action est choisie selon le signe de la sortie du programme.
//! L'évaluation exécute le programme à chaque pas avec l'observation courante
//! et retourne la somme des récompenses jusqu'à `done`.

use env::{Environment, cartpole::CartPole};
use rand::Rng;

use crate::interpret::Interpreter;

fn sortie_vers_action(output: f32) -> f32 {
    if output > 0.0 { 1.0 } else { -1.0 }
}

pub fn evaluation_prog(program: u64, rng: &mut impl Rng) -> f32 {
    let mut env = CartPole::default();
    // Un nouvel état initial évite que tous les programmes aient le même départ.
    let mut observation = env.reset(rng);
    let mut total_reward: f32 = 0.0;

    loop {
        let output = Interpreter::new(observation).run(program);
        let action = sortie_vers_action(output);
        let (new_obs, reward, done) = env.step(action, rng);
        observation = new_obs;
        total_reward += reward;

        if done {
            break;
        }
    }

    total_reward
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::pcgrng::PCGRng;

    #[test]
    fn eval_deterministe_meme_graine_et_prog() {
        let program: u64 = 0x123456789ABCDEF0;
        let mut rng1 = PCGRng::seed(42);
        let mut rng2 = PCGRng::seed(42);

        let score1 = evaluation_prog(program, &mut rng1);
        let score2 = evaluation_prog(program, &mut rng2);

        assert_eq!(score1, score2);
    }

    #[test]
    fn signe_sortie_selectionne_action_documentee() {
        assert_eq!(sortie_vers_action(1.0), 1.0);
        assert_eq!(sortie_vers_action(-1.0), -1.0);
        assert_eq!(sortie_vers_action(0.0), -1.0);
        assert_eq!(sortie_vers_action(f32::NAN), -1.0);
    }

    #[test]
    fn programme_positif_sort_positif_et_trame_nulle_sort_zero() {
        // Une instruction occupe 10 bits : des(2) | op(2) | src1(3) | src2(3).
        let instruction =
            |des: u64, op: u64, src1: u64, src2: u64| (des << 8) | (op << 6) | (src1 << 3) | src2;
        // Les codes 4..=7 désignent les observations de CartPole ;
        let division_entree_par_elle_meme = instruction(0, 3, 4, 4);
        let addition_dans_r1 = instruction(1, 0, 0, 0);
        let programme_positif: u64 = division_entree_par_elle_meme
            | (addition_dans_r1 << 10)
            | (addition_dans_r1 << 20)
            | (addition_dans_r1 << 30)
            | (addition_dans_r1 << 40)
            | (addition_dans_r1 << 50);
        let trame_zero = 0u64;

        let observation = [1.0, 0.0, 0.0, 0.0];
        let sortie_positive = Interpreter::new(observation).run(programme_positif);
        let sortie_zero = Interpreter::new(observation).run(trame_zero);

        assert!(sortie_positive > 0.0);
        assert_eq!(sortie_zero, 0.0);
    }
}
