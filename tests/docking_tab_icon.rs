//! パネルを並べる容器のタブの題名の前に置いたアイコンが、題名の文字と同じ色で描かれ、置いたぶんだけタブの幅が増え、
//! 置いていないタブには何も足されないことを、描いた図形で確かめる。

mod common;

use common::docking::{試験のパネル::*, 試験の画面, 試験の結果};
use common::docking_tree::並べ方;
use common::icon::見本;
use egui::Color32;
use sengen_egui::{テーマ, 明暗, 枠の木};

const 濃い紺: Color32 = Color32::from_rgb(0, 58, 112);
const 強調色の上の文字: Color32 = Color32::from_rgb(240, 248, 255);

fn 画面を作る(アイコンあり: bool) -> 試験の結果値 {
    let mut 画面 = 試験の画面::new(並べ方(枠の木::try_fromタブ(vec![甲, 乙])?)?);
    if アイコンあり {
        画面.甲のアイコン = Some(見本);
    }
    テーマ {
        強調色: Some(濃い紺),
        強調色の上の文字色: Some(強調色の上の文字),
        ..テーマ::基調から作る(明暗::濃色)
    }
    .適用する(&画面.本体);
    Ok(画面)
}

type 試験の結果値 = Result<試験の画面, Box<dyn std::error::Error>>;

fn 描き終えた出力(画面: &mut 試験の画面) -> egui::FullOutput {
    let _ = 画面.描く(vec![]);
    画面.描く(vec![])
}

/// 画像（アイコン）を貼った矩形の、貼った色と位置。
fn アイコンの貼り方(出力: &egui::FullOutput) -> Vec<(Color32, egui::Rect)> {
    common::shapes::平らな図形(出力)
        .into_iter()
        .filter_map(|図形| match 図形 {
            egui::Shape::Rect(矩形) if 矩形.brush.is_some() => Some((矩形.fill, 矩形.rect)),
            _ => None,
        })
        .collect()
}

fn 閉じるの左端(出力: &egui::FullOutput) -> Vec<f32> {
    common::glyph::文字の図形一覧(出力)
        .into_iter()
        .filter(|図形| 図形.galley.text() == "×")
        .map(|図形| 図形.pos.x)
        .collect()
}

#[test]
fn アイコンは前に出ているタブでは強調色の上の文字色で描く() -> 試験の結果 {
    let mut 画面 = 画面を作る(true)?;
    let 出力 = 描き終えた出力(&mut 画面);
    let 貼り方 = アイコンの貼り方(&出力);
    assert_eq!(貼り方.len(), 1);
    assert_eq!(貼り方[0].0, 強調色の上の文字);
    Ok(())
}

#[test]
fn アイコンは前に出ていないタブでは弱い文字色で描く() -> 試験の結果 {
    let mut 画面 = 画面を作る(true)?;
    let 乙を前に出す = 並べ方(枠の木::try_fromタブ(vec![乙, 甲])?)?;
    画面.並べ方 = 乙を前に出す;
    let 出力 = 描き終えた出力(&mut 画面);
    let 弱い文字色 = 画面.本体.style().visuals.weak_text_color();
    let 貼り方 = アイコンの貼り方(&出力);
    assert_eq!(貼り方.len(), 1);
    assert_eq!(貼り方[0].0, 弱い文字色);
    Ok(())
}

#[test]
fn アイコンを置いたタブはアイコンの幅だけ広がる() -> 試験の結果 {
    let 無し = 閉じるの左端(&描き終えた出力(&mut 画面を作る(false)?));
    let 有り = 閉じるの左端(&描き終えた出力(&mut 画面を作る(true)?));
    assert_eq!((無し.len(), 有り.len()), (2, 2));
    assert!(有り[0] > 無し[0] + 10.0, "{有り:?} {無し:?}");
    assert!((有り[1] - 無し[1] - (有り[0] - 無し[0])).abs() < 0.01);
    Ok(())
}

#[test]
fn アイコンを置いていなければ貼る画像は無い() -> 試験の結果 {
    let 出力 = 描き終えた出力(&mut 画面を作る(false)?);
    assert!(アイコンの貼り方(&出力).is_empty());
    Ok(())
}
