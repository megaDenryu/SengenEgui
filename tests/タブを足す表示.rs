//! 長いタブから追加ボタンを保護し、OS の別ウインドウでも候補を選べることを確かめる。

mod common;

use common::docking::{試験のパネル::*, 試験の画面, 試験の結果};
use common::docking_tree::{並べ方, 乙を外へ出した並べ方};
use common::タブを足すtest準備::{
    クリックする, 容器, 応答, 描く, 文字の中心
};
use sengen_egui::{文字表示, 枠の木, 選択肢};

#[test]
fn タブが帯を越えても追加ボタンを描いて押せる() -> 試験の結果 {
    let 前 = 並べ方(枠の木::try_fromタブ(vec![甲, 乙])?)?;
    let 題名 = "Long tab ".repeat(100);
    let 木 = || {
        容器(&前)
            .パネルを置く(甲, &題名, 文字表示("内容"))
            .タブを足す候補を出す(|枠| vec![選択肢("Add", 応答::追加(*枠))])
            .into()
    };
    let 本体 = egui::Context::default();
    let 出力 = 描く(&本体, vec![], &木).1;
    let 位置 = 文字の中心(&出力, "+");
    for 図形 in &出力.shapes {
        if let egui::Shape::Text(文字) = &図形.shape
            && 文字.galley.text() == 題名
        {
            assert!(図形.clip_rect.right() < 位置.x);
        }
    }
    assert!(クリックする(&本体, 位置, &木).is_empty());
    let 出力 = 描く(&本体, vec![], &木).1;
    let 受け取った = クリックする(&本体, 文字の中心(&出力, "Add"), &木);
    assert!(matches!(受け取った.as_slice(), [応答::追加(甲)]));
    Ok(())
}

#[test]
fn 別のosのウインドウでもその枠の候補を選べる() -> 試験の結果 {
    let 前 = 乙を外へ出した並べ方(枠の木::try_fromタブ(vec![甲, 乙])?)?;
    let 矩形 = egui::Rect::from_min_size(egui::pos2(1000.0, 100.0), egui::vec2(300.0, 200.0));
    let 画面 = 試験の画面::fromビューポートを開く(前.clone(), Some(矩形), 1.0);
    let 木 = || {
        容器(&前)
            .タブを足す候補を出す(
                |枠| vec![選択肢(format!("Add {枠:?}"), 応答::追加(*枠))],
            )
            .into()
    };
    let 本体 = &画面.本体;
    let _ = 描く(本体, vec![], &木);
    let mut ボタンの位置 = None;
    画面.開いたウインドウを変える(|中| {
        ボタンの位置 = 中.描いた出力.as_ref().map(|出力| 文字の中心(出力, "+"));
    });
    let mut 受け取った = Vec::new();
    for 文字 in ["+", "Add 乙"] {
        let 位置 = if 文字 == "+" {
            ボタンの位置.ok_or("別のウインドウを描いた出力が無い")?
        } else {
            let _ = 描く(本体, vec![], &木);
            let mut 位置 = None;
            画面.開いたウインドウを変える(|中| {
                位置 = 中.描いた出力.as_ref().map(|出力| 文字の中心(出力, 文字));
            });
            位置.ok_or("別のウインドウを描いた出力が無い")?
        };
        for 押した in [true, false] {
            画面.開いたウインドウを変える(|中| {
                中.出来事 = vec![
                    egui::Event::PointerMoved(位置),
                    common::ボタンの出来事(位置, egui::PointerButton::Primary, 押した),
                ]
            });
            受け取った.extend(描く(本体, vec![], &木).0);
        }
    }
    assert!(
        matches!(受け取った.as_slice(), [応答::追加(乙)]),
        "{受け取った:?}"
    );
    Ok(())
}
