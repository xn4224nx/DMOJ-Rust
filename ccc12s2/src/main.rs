/*
 * CCC '12 S2 - Aromatic Numbers
 * https://dmoj.ca/problem/ccc12s2
 */

fn main() {
    let mut buffer = String::new();
    let mut aromatic_digits: Vec<i32> = Vec::new();
    let mut final_value = 0;

    /* Read the aromatic number. */
    std::io::stdin().read_line(&mut buffer).unwrap();

    /* Parse the alternating Arabic and Roman digits. */
    for (digit_idx, raw_digit) in buffer.trim_end().chars().enumerate() {
        let digit = if digit_idx % 2 == 0 {
            raw_digit.to_digit(10).unwrap() as i32
        } else {
            match raw_digit {
                'I' => 1,
                'V' => 5,
                'X' => 10,
                'L' => 50,
                'C' => 100,
                'D' => 500,
                'M' => 1000,
                _ => panic!("Unsupported digit"),
            }
        };

        /* Invert the previous pair if the current Roman digit is larger. */
        if digit_idx % 2 != 0 && digit_idx > 1 && aromatic_digits[digit_idx - 2] < digit {
            aromatic_digits[digit_idx - 3] *= -1;
        }
        aromatic_digits.push(digit);
    }

    /* Every Roman number must have a Arabic counterpart. */
    assert!(aromatic_digits.len() % 2 == 0);

    dbg!(&aromatic_digits);

    /* Sum the digits together. */
    for digit_idx in (0..aromatic_digits.len()).step_by(2) {
        final_value += aromatic_digits[digit_idx] * aromatic_digits[digit_idx + 1];
    }

    /* Output the number. */
    println!("{}", final_value);
}
