// Des | OP | SRC1 | SRC2
// 2b  | 2b | 3b   | 3b   = 10 bits/instruction
// 00  | 00 | 000  | 000 R0
// 01  | 01 | 001  | 001 R1
// 10  | 10 | 010  | 010 R2
// 11  | 11 | 011  | 011 R3
//     |    | 100  | 100 I0
//     |    | 101  | 101 I1
//     |    | 110  | 110 I2
//     |    | 111  | 111 I3

use crate::decod::{Instruction, decode_trame};

// Struct Interpreter : cela reprsénte l'état d'une execution d'un programme, avec les registres et l'entrée du programme
pub struct Interpreter {
    input: [f32; 4],     // Entrée du programme x, x_dot, theta, theta_dot
    registres: [f32; 4], // Registres R0, R1, R2, R3
}

// Implémentation de l'interpréteur
impl Interpreter {
    // Crée un nouvel interpréteur avec l'entrée donnée
    // quand on a des entrées nouvelles, on crée un intepreteur avec ces entrées, et on execute le programme avec ces entrées
    // on initialise les registres à 0.0 car ils sont utilisés pour un seul programme
    pub fn new(input: [f32; 4]) -> Self {
        Interpreter {
            input,
            registres: [0.0; 4],
        }
    }

    // Lit la valeur d'une source (src) donnée, qui peut être un registre ou une entrée
    pub fn read_src(&self, src: u8) -> f32 {
        // changer u64 par trame
        match src {
            0b000 => self.registres[0], // R0
            0b001 => self.registres[1], // R1
            0b010 => self.registres[2], // R2
            0b011 => self.registres[3], // R3
            0b100 => self.input[0],     // I0
            0b101 => self.input[1],     // I1
            0b110 => self.input[2],     // I2
            0b111 => self.input[3],     // I3
            _ => unreachable!("src must be 3 bits, got {src}"),
        }
    }

    // Écrit une valeur dans un registre donné (des)
    pub fn write_des(&mut self, des: u8, value: f32) {
        match des {
            0b00 => self.registres[0] = value, // R0
            0b01 => self.registres[1] = value, // R1
            0b10 => self.registres[2] = value, // R2
            0b11 => self.registres[3] = value, // R3
            _ => unreachable!("des must be 2 bits, got {des}"),
        }
    }

    // Effectue une opération binaire sur deux sources (src1 et src2) et retourne le résultat
    pub fn do_operation(&self, op: u8, src1: f32, src2: f32) -> f32 {
        let result = match op {
            0b00 => src1 + src2, // ADD
            0b01 => src1 - src2, // SUB
            0b10 => src1 * src2, // MUL
            0b11 => {
                if src2 == 0.0 {
                    src1
                } else {
                    src1 / src2
                }
            } // DIV protégée si src2=0
            _ => unreachable!("op must be 2 bits, got {op}"),
        };

        // au cas où c'est infini ou NaN, on ne veut pas que ça arrive, donc on panique
        if result.is_finite() { result } else { 0.0 }
    }

    // Execute une séquence d'instructions sur l'interpréteur
    pub fn execute_decoded(&mut self, instruction: Instruction) {
        let src1 = self.read_src(instruction.src1);
        let src2 = self.read_src(instruction.src2);
        let result = self.do_operation(instruction.op, src1, src2);
        self.write_des(instruction.des, result);
    }

    // Exécute un programme donné (sous forme de tableau d'instructions) et retourne la valeur du registre R0 après l'exécution
    pub fn run(&mut self, program: u64) -> f32 {
        let trame = decode_trame(program);

        for instruction in trame.instructions {
            self.execute_decoded(instruction);
        }

        self.registres[0]
    }
}

#[cfg(test)]
#[allow(clippy::unusual_byte_groupings)]
mod tests {
    use super::*;

    #[test]
    fn test_run_simple() {
        let mut interpret = Interpreter::new([1.0, 2.0, 0.0, 0.0]);
        // R0=I0+I1=3 et après 5 fois 000000000 donc R0=R0+R0
        // donc 1+2 puis 3+3 6+6 12+12 24+24 58+58 =96
        assert_eq!(interpret.run(0b00_00_100_101), 96.0);
    }

    // test pour les opérations isolées
    #[test]
    fn test_add() {
        let interpret = Interpreter::new([0.0; 4]);
        assert_eq!(interpret.do_operation(0b00, 3.0, 2.0), 5.0);
        assert_eq!(interpret.do_operation(0b00, -3.0, 2.0), -1.0);
    }

    #[test]
    fn test_sub() {
        let interpret = Interpreter::new([0.0; 4]);
        assert_eq!(interpret.do_operation(0b01, 3.0, 2.0), 1.0);
        assert_eq!(interpret.do_operation(0b01, 2.0, 3.0), -1.0); // l'ordre compte
    }

    #[test]
    fn test_mul() {
        let interpret = Interpreter::new([0.0; 4]);
        assert_eq!(interpret.do_operation(0b10, 3.0, 2.0), 6.0);
        assert_eq!(interpret.do_operation(0b10, -3.0, 2.0), -6.0);
        assert_eq!(interpret.do_operation(0b10, 3.0, 0.0), 0.0);
    }

    #[test]
    fn test_div() {
        let interpret = Interpreter::new([0.0; 4]);
        assert_eq!(interpret.do_operation(0b11, 6.0, 2.0), 3.0);
        assert_eq!(interpret.do_operation(0b11, 2.0, 4.0), 0.5);
    }

    #[test]
    fn test_division_0() {
        let mut interpret = Interpreter::new([0.0; 4]);
        // R0=R0/R0 on teste la division par 0 qui doit donner 0
        assert_eq!(interpret.run(0b00_11_000_000), 0.0);
        assert_eq!(interpret.do_operation(0b11, 0.0, 0.0), 0.0);
        assert_eq!(interpret.do_operation(0b11, -6.0, -0.0), -6.0);
        assert_eq!(interpret.do_operation(0b11, 6.0, 0.0), 6.0);
    }

    #[test]
    fn test_debordement() {
        let interpret = Interpreter::new([0.0; 4]);
        // on fait une infini, et si infini alors 0.0
        assert_eq!(interpret.do_operation(0b10, f32::MAX, 2.0), 0.0);
    }

    #[test]
    fn test_read_src_input() {
        let interpret = Interpreter::new([1.0, 2.0, 3.0, 4.0]);
        assert_eq!(interpret.read_src(0b100), 1.0); // I0
        assert_eq!(interpret.read_src(0b101), 2.0); // I1
        assert_eq!(interpret.read_src(0b110), 3.0); // I2
        assert_eq!(interpret.read_src(0b111), 4.0); // I3
    }
    #[test]
    fn test_write_puis_read_reg() {
        let mut interpret = Interpreter::new([0.0; 4]);
        for r in 0..4u8 {
            interpret.write_des(r, r as f32 + 10.0);
        }
        for r in 0..4u8 {
            assert_eq!(interpret.read_src(r), r as f32 + 10.0);
        }
    }

    #[test]
    fn test_registres_init_a_zero() {
        let interpret = Interpreter::new([5.0; 4]);
        for r in 0..4u8 {
            assert_eq!(interpret.read_src(r), 0.0);
        }
    }

    #[test]
    fn test_write_dans_le_bon_registre() {
        let mut interpret = Interpreter::new([6.0, 2.0, 0.0, 0.0]);
        // R2 = I0 - I1 = 4
        interpret.execute_decoded(Instruction {
            des: 0b10,
            op: 0b01,
            src1: 0b100,
            src2: 0b101,
        });
        assert_eq!(interpret.read_src(0b010), 4.0); // R2 écrit
        assert_eq!(interpret.read_src(0b000), 0.0); // R0 intact
        assert_eq!(interpret.read_src(0b001), 0.0); // R1 intact
        assert_eq!(interpret.read_src(0b011), 0.0); // R3 intact
    }

    #[test]
    fn test_valeurs_invalides_remplacees_par_zero() {
        let interpret = Interpreter::new([0.0; 4]);
        assert_eq!(
            interpret.do_operation(0b00, f32::INFINITY, f32::NEG_INFINITY),
            0.0
        ); // inf + -inf = NaN
        assert_eq!(interpret.do_operation(0b01, f32::MAX, -f32::MAX), 0.0); // dépassement -> inf
        assert_eq!(interpret.do_operation(0b10, f32::NEG_INFINITY, 2.0), 0.0); // -inf
    }

    #[test]
    fn test_run_deterministe() {
        let programme: u64 = 0b00_10_100_101 | (0b01_00_000_100 << 10);
        let entree = [1.5, -2.0, 0.3, 4.0];
        let r1 = Interpreter::new(entree).run(programme);
        let r2 = Interpreter::new(entree).run(programme);
        assert_eq!(r1, r2);
    }

    #[test]
    #[should_panic]
    fn test_read_src_invalide() {
        let interpret = Interpreter::new([0.0; 4]);
        interpret.read_src(0b1000);
    }

    #[test]
    fn test_ordre_et_propagation() {
        // NOP = R3 = R3 + R3 (R3 reste à 0, ne perturbe ni R0 ni R1)
        let nop: u64 = 0b11_00_011_011;
        let i0: u64 = 0b01_00_100_101; // R1 = I0 + I1
        let i1: u64 = 0b00_10_001_110; // R0 = R1 * I2
        let programme = i0 | (i1 << 10) | (nop << 20) | (nop << 30) | (nop << 40) | (nop << 50);

        let mut interpret = Interpreter::new([1.0, 2.0, 5.0, 0.0]);
        // R1 = 1 + 2 = 3, puis R0 = 3 * 5 = 15
        assert_eq!(interpret.run(programme), 15.0);
    }

    #[test]
    fn test_ordre_inverse_donne_autre_resultat() {
        let nop: u64 = 0b11_00_011_011;
        let i0: u64 = 0b01_00_100_101;
        let i1: u64 = 0b00_10_001_110;
        // Ordre inversé : R0 = R1 * I2 s'exécute quand R1 vaut encore 0
        let programme = i1 | (i0 << 10) | (nop << 20) | (nop << 30) | (nop << 40) | (nop << 50);

        let mut interpret = Interpreter::new([1.0, 2.0, 5.0, 0.0]);
        assert_eq!(interpret.run(programme), 0.0);
    }

    #[test]
    fn test_bits_msb_ignores() {
        let programme: u64 = 0b00_00_100_101;
        let avec_msb: u64 = programme | (0b1111u64 << 60);

        let mut a = Interpreter::new([1.0, 2.0, 0.0, 0.0]);
        let mut b = Interpreter::new([1.0, 2.0, 0.0, 0.0]);
        assert_eq!(a.run(programme), b.run(avec_msb));
    }
}
