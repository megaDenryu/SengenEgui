//! 候補の選択は応答だけを発し、枠を見分ける値は前に出ているパネルから渡ることを確かめる。

mod common;

use common::docking::{試験のパネル::*, 試験の結果};
use common::docking_tree::{並べ方, 左右の木};
use common::output::文字を描いたか;
use common::タブを足すtest準備::{
    クリックする, 容器, 応答, 描く, 文字の中心
};
use sengen_egui::{並べ方の操作, 枠の木, 選択肢};

#[test]
fn 候補を選ぶと候補の応答だけを発して一覧を閉じる() -> 試験の結果 {
    let 前 = 並べ方(枠の木::try_fromタブ(vec![甲])?)?;
    let 木 = || {
        容器(&前)
            .タブを足す候補を出す(|枠| vec![選択肢("Add B", 応答::追加(*枠))])
            .into()
    };
    let 本体 = egui::Context::default();
    let 出力 = 描く(&本体, vec![], &木).1;
    assert!(クリックする(&本体, 文字の中心(&出力, "+"), &木).is_empty());
    let 出力 = 描く(&本体, vec![], &木).1;
    let 受け取った = クリックする(&本体, 文字の中心(&出力, "Add B"), &木);
    assert!(
        matches!(受け取った.as_slice(), [応答::追加(甲)]),
        "{受け取った:?}"
    );
    assert!(!文字を描いたか(&描く(&本体, vec![], &木).1, "Add B"));
    Ok(())
}

#[test]
fn 各枠の前に出ているパネルで候補を作る() -> 試験の結果 {
    let 前 = 並べ方(左右の木(&[甲, 丙], &[乙])?)?.try_apply操作(&並べ方の操作::前に出す(丙))?;
    let 木 = || {
        容器(&前)
            .タブを足す候補を出す(
                |枠| vec![選択肢(format!("Add {枠:?}"), 応答::追加(*枠))],
            )
            .into()
    };
    let 本体 = egui::Context::default();
    let 出力 = 描く(&本体, vec![], &木).1;
    let ボタン: Vec<_> = common::glyph::文字の図形一覧(&出力)
        .into_iter()
        .filter(|文字| 文字.galley.text() == "+")
        .map(|文字| egui::Rect::from_min_size(文字.pos, 文字.galley.size()).center())
        .collect();
    assert_eq!(ボタン.len(), 2);
    for (位置, パネル) in ボタン.into_iter().zip([丙, 乙]) {
        assert!(クリックする(&本体, 位置, &木).is_empty());
        let 出力 = 描く(&本体, vec![], &木).1;
        let 候補の位置 = 文字の中心(&出力, &format!("Add {パネル:?}"));
        let 受け取った = クリックする(&本体, 候補の位置, &木);
        assert!(matches!(受け取った.as_slice(), [応答::追加(枠)] if *枠 == パネル));
    }
    Ok(())
}

#[test]
fn 関数を渡さなければ追加ボタンを描かずタブの操作を保つ() -> 試験の結果 {
    let 前 = 並べ方(枠の木::try_fromタブ(vec![甲, 乙])?)?;
    let 木 = || 容器(&前).into();
    let 本体 = egui::Context::default();
    let 出力 = 描く(&本体, vec![], &木).1;
    assert!(!文字を描いたか(&出力, "+"));
    let 受け取った = クリックする(&本体, 文字の中心(&出力, "B"), &木);
    assert!(matches!(受け取った.as_slice(), [応答::変更(変更)]
        if 変更.操作() == &並べ方の操作::前に出す(乙)));
    Ok(())
}

#[test]
fn 候補が空なら追加ボタンを押しても一覧を開かない() -> 試験の結果 {
    let 前 = 並べ方(枠の木::try_fromタブ(vec![甲])?)?;
    let 木 = || 容器(&前).タブを足す候補を出す(|_| vec![]).into();
    let 本体 = egui::Context::default();
    let 出力 = 描く(&本体, vec![], &木).1;
    assert!(クリックする(&本体, 文字の中心(&出力, "+"), &木).is_empty());
    assert!(!egui::Popup::is_any_open(&本体));
    Ok(())
}

#[test]
fn 追加ボタンは帯の右端でなく最後のタブの直後に置く() -> 試験の結果 {
    let 前 = 並べ方(枠の木::try_fromタブ(vec![甲])?)?;
    let 木 = || {
        容器(&前)
            .タブを足す候補を出す(|枠| vec![選択肢("Add B", 応答::追加(*枠))])
            .into()
    };
    let 本体 = egui::Context::default();
    let 出力 = 描く(&本体, vec![], &木).1;
    let 追加の位置 = 文字の中心(&出力, "+");
    assert!(
        追加の位置.x < 200.0,
        "帯の幅は800。最後のタブの直後にあるはずが {追加の位置:?}"
    );
    Ok(())
}
