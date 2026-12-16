/*
 * Tests for main.rs
 */

#![allow(deprecated)]
use assert_cmd::{Command, pkg_name};

#[test]
fn full_program_exp0() {
    let mut cmd = Command::cargo_bin(pkg_name!()).unwrap();
    let assert = cmd.write_stdin(concat!("C258TJKD69QAHSTJA\n",)).assert();
    assert.success().stdout(concat!(
        "Cards Dealt              Points\n",
        "Clubs 2 5 8 T J K             4\n",
        "Diamonds 6 9 Q A              6\n",
        "Hearts                        3\n",
        "Spades T J A                  5\n",
        "                       Total 18\n",
    ));
}

#[test]
fn full_program_exp1() {
    let mut cmd = Command::cargo_bin(pkg_name!()).unwrap();
    let assert = cmd.write_stdin(concat!("CAD578KAHAS47TQKA\n",)).assert();
    assert.success().stdout(concat!(
        "Cards Dealt              Points\n",
        "Clubs A                       6\n",
        "Diamonds 5 7 8 K A            7\n",
        "Hearts A                      6\n",
        "Spades 4 7 T Q K A            9\n",
        "                       Total 28\n",
    ));
}

#[test]
fn full_program_exp2() {
    let mut cmd = Command::cargo_bin(pkg_name!()).unwrap();
    let assert = cmd.write_stdin(concat!("CDHS\n",)).assert();
    assert.success().stdout(concat!(
        "Cards Dealt              Points\n",
        "Clubs                         3\n",
        "Diamonds                      3\n",
        "Hearts                        3\n",
        "Spades                        3\n",
        "                       Total 12\n",
    ));
}

#[test]
fn full_program_exp3() {
    let mut cmd = Command::cargo_bin(pkg_name!()).unwrap();
    let assert = cmd
        .write_stdin(concat!("C23456789TD23456789TH23456789TS23456789T\n",))
        .assert();
    assert.success().stdout(concat!(
        "Cards Dealt              Points\n",
        "Clubs 2 3 4 5 6 7 8 9 T       0\n",
        "Diamonds 2 3 4 5 6 7 8 9 T    0\n",
        "Hearts 2 3 4 5 6 7 8 9 T      0\n",
        "Spades 2 3 4 5 6 7 8 9 T      0\n",
        "                        Total 0\n",
    ));
}
