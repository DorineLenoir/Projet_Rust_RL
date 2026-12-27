/// Des | OP | SRC1 | SRC2
/// 2b  | 2b | 3b   | 3b   = 10 bits/instruction
/// 00  | 00 | 000  | 000 R0
/// 01  | 01 | 001  | 001 R1
/// 10  | 10 | 010  | 010 R2
/// 11  | 11 | 011  | 011 R3
///     |    | 100  | 100 I0
///     |    | 101  | 101 I1
///     |    | 110  | 110 I2
///     |    | 111  | 111 I3

/// L'indice 0 correspond à l'instruction de poids faible (bits 0..9)
/// et l'indice 5 à l'instruction de poids fort (bits 50..59)
/// et les 4 bits de poids fort (60..63) sont ignorés

/// I0..I3 sont les entrées du programme, qui sont les 4 valeurs de l'état
/// de l'environnement CartPole : x, x_dot, theta, theta_dot

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Instruction {
    pub des: u8,  // 2 bits
    pub op: u8,   // 2 bits
    pub src1: u8, // 3 bits
    pub src2: u8, // 3 bits
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Trame {
    pub instructions: [Instruction; 6],
}

pub fn decode_trame(trame: u64) -> Trame {
    // Découpe la trame en six instructions de 10 bits, puis décode chacune.
    let instructions: [Instruction; 6] = std::array::from_fn(|i| {
        // Extrait les 10 bits de l'instruction située à l'indice `i`.
        let instruction_bits = ((trame >> (i * 10)) & 0x3FF) as u16;
        decode_instruction(instruction_bits)
    });

    // Assemble les instructions décodées dans une trame.
    Trame { instructions }
}
pub fn decode_instruction(instruction: u16) -> Instruction {
    let des = ((instruction >> 8) & 0b11) as u8;
    let op = ((instruction >> 6) & 0b11) as u8;
    let src1 = ((instruction >> 3) & 0b111) as u8;
    let src2 = (instruction & 0b111) as u8;

    Instruction {
        des,
        op,
        src1,
        src2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_instruction() {
        // On ignore les 6 bits de poids fort
        let avec_msb: u16 = 0b111111_1101010011; // Exemple d'instruction avec les bits ignorés à 1
        let sans_msb: u16 = 0b000000_1101010011;

        let expected = Instruction {
            des: 0b11,
            op: 0b01,
            src1: 0b010,
            src2: 0b011,
        };

        assert_eq!(decode_instruction(avec_msb), expected);
        assert_eq!(decode_instruction(sans_msb), expected);
    }

    // Ordre et decodage des instructions dans la trame
    // La trame est lue du bit 0 au bit 59
    // Les 4 bits msb (60..63) sont ignorés

    #[test]
    fn test_ordre_decode_trame() {
        let trame: u64 = 0b1111_1111101101_1100011011_1011010110_0110101001_0001110010_1110101001;

        let decoded = decode_trame(trame);

        // Résultats attendus, dans l'ordre de lecture : des, op, src1, src2.
        let expected = [
            Instruction {
                des: 0b11,
                op: 0b10,
                src1: 0b101,
                src2: 0b001,
            }, // instruction 0
            Instruction {
                des: 0b00,
                op: 0b01,
                src1: 0b110,
                src2: 0b010,
            }, // instruction 1
            Instruction {
                des: 0b01,
                op: 0b10,
                src1: 0b101,
                src2: 0b001,
            }, // instruction 2
            Instruction {
                des: 0b10,
                op: 0b11,
                src1: 0b010,
                src2: 0b110,
            }, // instruction 3
            Instruction {
                des: 0b11,
                op: 0b00,
                src1: 0b011,
                src2: 0b011,
            }, // instruction 4
            Instruction {
                des: 0b11,
                op: 0b11,
                src1: 0b101,
                src2: 0b101,
            }, // instruction 5
        ];

        assert_eq!(decoded.instructions, expected);
    }

    // Independances des bits msb
    // Deux trames identiques sauf les 4 bits de poids fort (60..63)
    // Doivent produire le même résultat après décodage

    #[test]
    fn test_msb_independence() {
        let trame_msb_1: u64 =
            0b1111_1111101101_1100011011_1011010110_0110101001_0001110010_0101001001;
        let trame_msb_0: u64 =
            0b0000_1111101101_1100011011_1011010110_0110101001_0001110010_0101001001;

        let decoded_1 = decode_trame(trame_msb_1);
        let decoded_0 = decode_trame(trame_msb_0);

        assert_eq!(decoded_1.instructions, decoded_0.instructions);
    }

    // Detection d'un mauvais décalage de bits dans le decodeur
    #[test]
    fn test_detection_decalage_bits_decodeur() {
        let trame: u64 = 0b1111_0000100000_0000010000_0000001000_0000000100_0000000010_0000000001;

        let decoded = decode_trame(trame);

        let attendu = [
            Instruction {
                des: 0,
                op: 0,
                src1: 0,
                src2: 0b001,
            },
            Instruction {
                des: 0,
                op: 0,
                src1: 0,
                src2: 0b010,
            },
            Instruction {
                des: 0,
                op: 0,
                src1: 0,
                src2: 0b100,
            },
            Instruction {
                des: 0,
                op: 0,
                src1: 0b001,
                src2: 0b000,
            },
            Instruction {
                des: 0,
                op: 0,
                src1: 0b010,
                src2: 0b000,
            },
            Instruction {
                des: 0,
                op: 0,
                src1: 0b100,
                src2: 0b000,
            },
        ];
        assert_eq!(decoded.instructions, attendu);
    }

    // Teste trame nulle
    #[test]
    fn test_trame_nulle() {
        let trame: u64 = 0;
        let decoded = decode_trame(trame);

        assert_eq!(
            decoded.instructions,
            [Instruction {
                des: 0,
                op: 0,
                src1: 0,
                src2: 0
            }; 6]
        );
    }
}
