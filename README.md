# Projet RUST Zeineb DAAS, Dorine LENOIR

Ce projet entraîne un agent pour l’environnement CartPole par programmation génétique linéaire (LGP). Chaque programme est encodé dans un `u64` et contient six instructions qui transforment les observations en une action. Une sélection des meilleurs programmes et la mutation de leurs copies font évoluer la population au fil des générations.

## Prérequis et lancement

Rust récent (édition 2024).

```sh
cargo run --release                         # entraînement (le mode debug est beaucoup plus lent)
cargo test                                  # tests
cargo fmt --all -- --check                  # formatage
cargo clippy --all-targets -- -D warnings   # analyse statique
```

Sortie attendue de `cargo run --release` :
Generation x : best score y
average over 100 episodes : 476.84

## Architecture

| Chemin | Rôle |
|---|---|
| `env/` | Environnement fourni par l'enseignant (CartPole, PCGRng) |
| `lgp/src/decod.rs` | Décodage d'un programme `u64` en ses six instructions. |
| `lgp/src/interpret.rs` | Interprétation des instructions à chaque pas. |
| `lgp/src/mutation.rs` | Inversion aléatoire des bits utiles de chaque programme selon le taux de mutation. |
| `lgp/src/selection.rs` | Classement des programmes par score et conservation de la proportion d'élite. |
| `lgp/src/evolution.rs` | Construction d'une nouvelle génération à partir des survivants et de leurs copies mutées. |
| `lgp/src/evaluation.rs` | Conversion de la sortie R0 en action (`sortie_vers_action`), évaluation d'un programme sur un épisode de CartPole et calcul de son score. |
| `lgp/src/train.rs` | Boucle sur les générations (évaluation, sélection, nouvelle génération) et historique du meilleur score. |
| `lgp/src/main.rs` | Point d'entrée du programme : initialisation, lancement de l'entraînement et affichage des résultats. |
| `lgp/tests/` | Tests d'intégration |

## Format d'un programme

6 instructions de 10 bits : `dest (2) | op (2) | src1 (3) | src2 (3)`.

- Instruction 0 : bits 9 à 0. Instruction 5 : bits 59 à 50. Bits 63 à 60 ignorés.
- Sources : `000` à `011` = R0 à R3, `100` à `111` = I0 à I3 (observation).
- Opérations : `+ − × ÷`. Division par zéro protégée, valeurs non finies ramenées à 0.
- Sortie = R0. Si R0 > 0, pousser à droite, sinon à gauche.

## Algorithme

1. Évaluation : un épisode par programme.
2. Sélection : la proportion `p` des meilleurs, arrondie vers le haut.
3. Mutation : chaque bit utile est inversé avec une probabilité donnée.
4. Nouvelle génération : survivants conservés et copies mutées.

| Hyperparamètre | Valeur |
|---|---|
| Population | 100 |
| Générations | 100 |
| Taux de survie | 0,2 |
| Probabilité d'inversion d'un bit | 0,02 |
| Graine | 42 |

## Résultats

- Meilleur score de 500 atteint dès la génération 2.
- Protocole du test d'intégration (population 30, 20 générations, 5 graines) :
  - Référence aléatoire : moyenne de 15,79 (20 programmes aléatoires évalués chacun sur 5 graines).
  - Programme entraîné : score moyen de 392,2.
- Protocole de `main.rs` (population 100, 100 générations, 100 épisodes) :
  - Programme entraîné : moyenne de 476,84.
  - Référence aléatoire : [à mesurer sur 100 épisodes, ou retirer cette ligne].

L'évaluation pendant l'entraînement est bruitée (un seul épisode par programme).

## Tests et déterminisme

Il y a 52 tests, dont 50 unitaires et 2 d'intégration.
Un test vérifie qu'un entraînement avec la même graine donne le même résultat.

## Choix de conception et limites

- Registres remis à 0 à chaque pas : les registres représentent l’état calculé du programme à partir des observations courantes. Les remettre à 0 évite qu’une exécution passée influence le calcul suivant et garantit une interprétation déterministe de chaque état.
- Un épisode par évaluation : cette stratégie conserve un coût d’évaluation faible dans une population de 100 programmes sur 100 générations. Elle rend toutefois la sélection bruitée, puisqu’un programme peut profiter d’un épisode favorable ou être pénalisé par un épisode défavorable.
- Tri par sélection en O(n²) : l’implémentation simple de tri est suffisante pour cette petite population et n’introduit pas de dépendance externe. Pour des populations nettement plus grandes, un algorithme en O(n log n) serait préférable.
- Environnement (CartPole ou Mountain Car) : limite connue, en attente de confirmation de l'enseignant sur l'environnement attendu. [JE SAIS PAS QUOI METTRE]

## Répartition du travail et usage de l'IA

| Fichier / tâche | Responsable |
|---|---|
| `decod.rs` et ses tests | Zeineb |
| `mutation.rs` et ses tests | Zeineb |
| `evaluation.rs` et ses tests | Zeineb |
| `lib.rs`, licences, tests d'intégration | Zeineb |
| `interpret.rs` et ses tests | Dorine |
| `selection.rs` et ses tests | Dorine |
| `evolution.rs` et ses tests | Dorine |
| `train.rs` | Dorine (code), Zeineb (tests) |
| `main.rs` | Dorine |
| README, CI, clippy/fmt | Zeineb |

Usage de l'IA :
- **Fichiers de Zeineb :** l'explication de concepts (modules, `from_fn`, traits), la lecture de messages d'erreur, la relecture de code, les idées de tests et de sabotages, la conception de l'architecture et l'aide pour Git, la CI et le README. `AGENTS.md` était actif dans VS Code et CLaude l'assistant a donc bien posé des quetions et signalé des erreurs sans fournir le code.

- **Fichiers de Dorine :** [à compléter par Dorine].

## Licence

[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), au choix.