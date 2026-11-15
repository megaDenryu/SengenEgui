//! タブの帯にメインのウインドウの題の帯を兼ねさせたとき、右上のボタンで最小化・最大化・閉じるの命令を送り、
//! 帯の空きのドラッグでウインドウを動かし、2回押すと最大化し、縁のドラッグで大きさの変更を始めることを確かめる。
//! 兼ねさせなければ、右上を押しても命令を送らないことも確かめる。画面は 800×600 である。

mod common;

use common::docking::{試験のパネル::*, 試験の画面, 試験の結果};
use common::docking_tree::{並べ方, 左右の木};
use sengen_egui::枠の木;

fn 兼ねる画面() -> Result<試験の画面, Box<dyn std::error::Error>> {
    let mut 画面 = 試験の画面::new(並べ方(枠の木::try_fromタブ(vec![甲])?)?);
    画面.題の帯を兼ねる = true;
    Ok(画面)
}

#[test]
fn 右上の3つのボタンは最小化と最大化と閉じるの命令を送る() -> 試験の結果 {
    let mut 画面 = 兼ねる画面()?;
    let 最小化 =
        画面.左クリックしてメインへの命令を集める(egui::pos2(700.0, 12.0));
    let 最大化 =
        画面.左クリックしてメインへの命令を集める(egui::pos2(740.0, 12.0));
    let 閉じる =
        画面.左クリックしてメインへの命令を集める(egui::pos2(780.0, 12.0));
    assert_eq!(最小化, vec![egui::ViewportCommand::Minimized(true)]);
    assert_eq!(最大化, vec![egui::ViewportCommand::Maximized(true)]);
    assert_eq!(閉じる, vec![egui::ViewportCommand::Close]);
    Ok(())
}

#[test]
fn 兼ねさせなければ右上を押しても命令を送らない() -> 試験の結果 {
    let mut 画面 = 試験の画面::new(並べ方(枠の木::try_fromタブ(vec![甲])?)?);
    assert_eq!(
        画面.左クリックしてメインへの命令を集める(egui::pos2(780.0, 12.0)),
        vec![]
    );
    Ok(())
}

#[test]
fn 帯の空きをドラッグするとウインドウを動かし始める() -> 試験の結果 {
    let mut 画面 = 兼ねる画面()?;
    let 命令 = 画面.左ドラッグしてメインへの命令を集める(
        egui::pos2(300.0, 12.0),
        egui::pos2(340.0, 40.0),
    );
    assert_eq!(命令, vec![egui::ViewportCommand::StartDrag]);
    assert!(画面.変更の並び.is_empty(), "並べ方は変えない");
    Ok(())
}

#[test]
fn 帯の空きを2回押すと最大化する() -> 試験の結果 {
    let mut 画面 = 兼ねる画面()?;
    let mut 命令 =
        画面.左クリックしてメインへの命令を集める(egui::pos2(300.0, 12.0));
    命令.extend(画面.左クリックしてメインへの命令を集める(egui::pos2(300.0, 12.0)));
    assert_eq!(命令, vec![egui::ViewportCommand::Maximized(true)]);
    Ok(())
}

#[test]
fn 左右に分けると右の枠だけにボタンを置き左の枠の空きでもウインドウを動かす() -> 試験の結果 {
    let mut 画面 = 試験の画面::new(並べ方(左右の木(&[甲], &[乙])?)?);
    画面.題の帯を兼ねる = true;
    let 左の空き = 画面.左ドラッグしてメインへの命令を集める(
        egui::pos2(300.0, 12.0),
        egui::pos2(340.0, 40.0),
    );
    let 右の閉じる =
        画面.左クリックしてメインへの命令を集める(egui::pos2(780.0, 12.0));
    assert_eq!(左の空き, vec![egui::ViewportCommand::StartDrag]);
    assert_eq!(右の閉じる, vec![egui::ViewportCommand::Close]);
    Ok(())
}

#[test]
fn 左の縁をドラッグすると大きさの変更を始める() -> 試験の結果 {
    let mut 画面 = 兼ねる画面()?;
    let 命令 = 画面.左ドラッグしてメインへの命令を集める(
        egui::pos2(1.0, 300.0),
        egui::pos2(-30.0, 300.0),
    );
    assert_eq!(
        命令,
        vec![egui::ViewportCommand::BeginResize(
            egui::ResizeDirection::West
        )]
    );
    Ok(())
}
