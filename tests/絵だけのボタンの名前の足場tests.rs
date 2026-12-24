//! 足場テスト: 文字を持たない絵だけのボタンが、説明を読み上げの名前として出し、押せるかも出すことを、読み上げの節点で確かめる。確かめ終えたら消す。

mod common;

use common::docking::{試験のパネル, 試験の結果};
use common::docking_tree::並べ方;
use common::icon::{別の見本, 見本, 読めない};
use common::タブを足すtest準備::{入りきらないタブの容器, 描く, 応答};
use egui::accesskit::Role;
use sengen_egui::{
    アイコンのボタン, アイコンの選択ボタン, ノード, ボタン, 切り替えの群, 枠の木, 縦積み, 連結したボタン, 選択肢, 選択ボタン,
};

type 節点 = (String, bool); // 名前と、押せるか

fn 名前list(木を組む: &dyn Fn() -> ノード<応答>) -> (Vec<節点>, usize) {
    let 本体 = egui::Context::default();
    本体.enable_accesskit();
    let mut 出力 = 描く(&本体, vec![], 木を組む).1;
    for _ in 0..3 {
        出力 = 描く(&本体, vec![], 木を組む).1;
    }
    let 更新 = 出力.platform_output.accesskit_update.unwrap();
    let ボタンlist: Vec<_> = 更新.nodes.iter().map(|(_, 節点)| 節点).filter(|節点| 節点.role() == Role::Button).collect();
    let 名前あり = ボタンlist.iter().filter_map(|節点| 節点.label().map(|名前| (名前.to_string(), !節点.is_disabled()))).collect();
    let 名前なし = ボタンlist.iter().filter(|節点| 節点.label().is_none_or(str::is_empty)).count();
    (名前あり, 名前なし)
}

fn 応() -> 応答 {
    応答::追加(試験のパネル::甲)
}

#[test]
fn 絵だけのボタンは説明を名前にする() {
    let (名前, 名前なし) = 名前list(&|| {
        縦積み(vec![
            アイコンのボタン(&見本, "ファイルを開く", 応()).into(),
            アイコンのボタン(&見本, "保存する", 応()).有効(false).into(),
            アイコンのボタン(&見本, "枠の無いボタン", 応()).枠なし().小さい().into(),
            アイコンのボタン(&読めない, "読めない絵", 応()).into(),
            アイコンの選択ボタン(&別の見本, "選んだ道具", true, 応()).into(),
            アイコンの選択ボタン(&別の見本, "選んでいない道具", false, 応()).into(),
            連結したボタン(vec![アイコンのボタン(&見本, "連結の左", 応()), ボタン("連結の右", 応())]).into(),
            切り替えの群(vec![アイコンの選択ボタン(&見本, "群の左", true, 応()), 選択ボタン("群の右", false, 応())]).into(),
            ボタン("文字のボタン", 応()).前にアイコン(&見本).into(),
        ])
        .into()
    });
    println!("{名前:?} 名前なし {名前なし}");
    let 期待 = [
        ("ファイルを開く", true),
        ("保存する", false),
        ("枠の無いボタン", true),
        ("読めない絵", true),
        ("選んだ道具", true),
        ("選んでいない道具", true),
        ("連結の左", true),
        ("連結の右", true),
        ("群の左", true),
        ("群の右", true),
        ("文字のボタン", true),
    ];
    for (期待の名前, 押せるか) in 期待 {
        assert!(名前.contains(&(期待の名前.to_string(), 押せるか)), "無い: {期待の名前}");
    }
    assert_eq!(名前.len(), 期待.len());
    assert_eq!(名前なし, 0);
}

#[test]
fn タブの帯の絵の印は説明を名前にする() -> 試験の結果 {
    let 並び = 並べ方(枠の木::try_fromタブ(vec![試験のパネル::甲, 試験のパネル::乙, 試験のパネル::丙])?)?;
    let (名前, 名前なし) = 名前list(&|| {
        入りきらないタブの容器(&並び)
            .タブを足す候補を出す(|_| vec![選択肢("足す", 応())])
            .タブを足す印にアイコンを使う(&見本, "タブを足す")
            .まとめたタブのメニューの印にアイコンを使う(&見本, "ほかのタブ")
            .into()
    });
    println!("{名前:?} 名前なし {名前なし}");
    assert!(名前.contains(&("タブを足す".to_string(), true)));
    assert!(名前.contains(&("ほかのタブ".to_string(), true)));
    assert_eq!(名前なし, 0);
    Ok(())
}
