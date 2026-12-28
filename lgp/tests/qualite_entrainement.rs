use env::pcgrng::PCGRng;
use prog64::{
    decod::decode_trame, evaluation::evaluation_prog, interpret::Interpreter, train::train,
};
use rand::RngExt;

#[test]
fn trame_connue_produit_action_positive() {
    // R0 = I0 / I0, puis des instructions sans effet sur R0.
    let instruction =
        |des: u64, op: u64, src1: u64, src2: u64| (des << 8) | (op << 6) | (src1 << 3) | src2;
    let division = instruction(0, 3, 4, 4);
    let maintien_r0 = instruction(1, 0, 0, 0);
    let trame = division
        | (maintien_r0 << 10)
        | (maintien_r0 << 20)
        | (maintien_r0 << 30)
        | (maintien_r0 << 40)
        | (maintien_r0 << 50);

    let decodee = decode_trame(trame);
    assert_eq!(decodee.instructions[0].des, 0);
    assert_eq!(decodee.instructions[0].op, 3);
    assert_eq!(decodee.instructions[0].src1, 4);
    assert_eq!(decodee.instructions[0].src2, 4);

    let sortie = Interpreter::new([1.0, 0.0, 0.0, 0.0]).run(trame);
    let action = if sortie > 0.0 { 1.0 } else { -1.0 };
    assert_eq!(action, 1.0);
}

#[test]
fn l_entrainement_ameliore_le_score_moyen() {
    // 1. Entraînement reproductible avec une graine fixe.
    let graine_entrainement = 42;
    let (_historique, programme_entraine) = train(graine_entrainement, 30, 20, 0.2, 0.02);

    // 2. Graines d’évaluation fixes, toutes différentes de la graine d’entraînement.
    let graines_evaluation = [7u64, 19, 31, 43, 73];

    // Moyenne de plusieurs programmes aléatoires indépendants du programme entraîné.
    let mut rng_random = PCGRng::seed(1234);
    let programmes_aleatoires: Vec<u64> = (0..20).map(|_| rng_random.random()).collect();

    let mut total_entraine = 0.0f64;
    let mut total_aleatoire = 0.0f64;

    // 3. Tous les programmes sont évalués sur exactement les mêmes graines.
    for &graine in &graines_evaluation {
        let mut rng_entraine = PCGRng::seed(graine);
        total_entraine += evaluation_prog(programme_entraine, &mut rng_entraine) as f64;

        for &programme_aleatoire in &programmes_aleatoires {
            let mut rng_aleatoire = PCGRng::seed(graine);
            total_aleatoire += evaluation_prog(programme_aleatoire, &mut rng_aleatoire) as f64;
        }
    }

    let moyenne_entraine = total_entraine / graines_evaluation.len() as f64;
    let moyenne_aleatoire =
        total_aleatoire / (graines_evaluation.len() * programmes_aleatoires.len()) as f64;

    println!("moyenne entraînée={moyenne_entraine}, moyenne aléatoire={moyenne_aleatoire}");

    // 4. Le programme entraîné doit obtenir une moyenne supérieure.
    assert!(
        moyenne_entraine > moyenne_aleatoire,
        "le programme entraîné doit battre le programme aléatoire : entraîné={moyenne_entraine}, aléatoire={moyenne_aleatoire}"
    );
}
