//! パネルを並べる容器のタブの「×」が、前に出ているタブでは強調色の地の上で読める色で描かれ、前に出ていないタブでは弱い文字色で描かれることを、
//! 強調色を濃くしたテーマで描いた文字の書式の色で確かめる。

mod common;

use common::docking::{試験のパネル::*, 試験の画面, 試験の結果};
use common::docking_tree::並べ方;
use egui::Color32;
use sengen_egui::{テーマ, 明暗, 枠の木};

const 濃い紺: Color32 = Color32::from_rgb(0, 58, 112);
const 強調色の上の文字: Color32 = Color32::from_rgb(240, 248, 255);

fn 閉じるの色の並び(画面: &mut 試験の画面) -> Vec<Color32> {
    let _ = 画面.描く(vec![]);
    let 出力 = 画面.描く(vec![]);
    common::glyph::文字の図形一覧(&出力)
        .into_iter()
        .filter(|図形| 図形.galley.text() == "×")
        .filter_map(|図形| {
            図形
                .galley
                .job
                .sections
                .first()
                .map(|区切り| 区切り.format.color)
        })
        .collect()
}

#[test]
fn 前に出ているタブの閉じるボタンは強調色の上の文字色で描き前に出ていないタブは弱い文字色で描く()
-> 試験の結果 {
    let mut 画面 = 試験の画面::new(並べ方(枠の木::try_fromタブ(vec![甲, 乙])?)?);
    テーマ {
        強調色: Some(濃い紺),
        強調色の上の文字色: Some(強調色の上の文字),
        ..テーマ::基調から作る(明暗::濃色)
    }
    .適用する(&画面.本体);
    let 弱い文字色 = 画面.本体.style().visuals.weak_text_color();
    assert_eq!(
        閉じるの色の並び(&mut 画面),
        vec![強調色の上の文字, 弱い文字色]
    );
    Ok(())
}
