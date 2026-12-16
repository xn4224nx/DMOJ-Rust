/*
 * CCC '01 S1 - Keeping Score
 * https://dmoj.ca/problem/ccc01s1
 */

const SUIT_COUNT: usize = 4;
const LINE_LENGTH: usize = 30;

fn main() {
    let mut buffer = String::new();
    let mut player_hand = vec![Vec::new(); SUIT_COUNT];
    let mut suit_guide = Vec::with_capacity(SUIT_COUNT);

    /* Read the cards in the players hand. */
    std::io::stdin().read_line(&mut buffer).unwrap();

    /* Extract the cards for each suit. */
    let mut suit_idx = 0;
    for raw_card in buffer.trim_end().chars() {
        /* Detect the start of a new suit. */
        if "CDHS".contains(raw_card) {
            suit_idx += 1;
            suit_guide.push(raw_card);
            continue;
        }
        player_hand[suit_idx - 1].push(raw_card)
    }

    /* Calculate the score for each suit. */
    let all_scores = (0..SUIT_COUNT)
        .map(|x| calc_suit_score(&player_hand[x]))
        .collect::<Vec<usize>>();

    println!(
        "{}",
        show_final_score(&player_hand, &suit_guide, &all_scores)
    );
}

fn calc_suit_score(suit_cards: &Vec<char>) -> usize {
    let mut card_score = 0;

    /* There are bonuses for lower counts of cards. */
    let bonus = match suit_cards.len() {
        0 => 3,
        1 => 2,
        2 => 1,
        _ => 0,
    };

    /* Only face cards contribute to the score. */
    if !suit_cards.is_empty() {
        for card in suit_cards.into_iter() {
            card_score += match card {
                'A' => 4,
                'K' => 3,
                'Q' => 2,
                'J' => 1,
                _ => 0,
            }
        }
    }
    return bonus + card_score;
}

fn show_final_score(
    player_hand: &Vec<Vec<char>>,
    suit_order: &Vec<char>,
    suit_scores: &Vec<usize>,
) -> String {
    let mut total_score = 0;

    /* Add the column names in. */
    let mut output = String::from("Cards Dealt");
    for _ in 0..(LINE_LENGTH - 16) {
        output.push(' ');
    }
    output.push_str("Points\n");

    /* Add in the cards and score for each suit.  */
    for suit_idx in 0..SUIT_COUNT {
        total_score += suit_scores[suit_idx];
        let mut suit_line = String::new();

        /* What is the name of the suit? */
        suit_line.push_str(match suit_order[suit_idx] {
            'C' => "Clubs",
            'D' => "Diamonds",
            'H' => "Hearts",
            'S' => "Spades",
            _ => unimplemented!(),
        });

        /* What cards are in the suit? */
        for card in player_hand[suit_idx].iter() {
            suit_line.push(' ');
            suit_line.push(*card);
        }

        /* Pad the line with whitespace up to 32 chars. */
        while suit_line.len() < LINE_LENGTH {
            suit_line.push(' ');
        }

        /* Add in the score for this suit. */
        suit_line.push_str(&suit_scores[suit_idx].to_string());
        suit_line.push('\n');
        output.push_str(&suit_line);
    }

    /* Add in the total score line. */
    let final_score_visual = total_score.to_string();
    for _ in 0..(LINE_LENGTH - final_score_visual.len() - 5) {
        output.push(' ');
    }
    output.push_str(&format!("Total {}", final_score_visual));

    return output;
}
