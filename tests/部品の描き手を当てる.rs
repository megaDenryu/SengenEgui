//! 部品の描き手を画面の全体へ適用すると、描き手を呼ぶ部品が、egui の地と枠を描かず、描き手の図形を部品の文字より先に描くことを確かめる。
//! 描き手は種類ごとの色で部品の矩形を塗り、出力の図形からその矩形の位置と描く順を読む。

mod common;

use common::部品の描き手test準備::*;
use sengen_egui::{
    アイコンのボタン, スタイル, チェックボックス, ノード, ボタン, モーダル, 切り替えの群, 子,
    文字表示, 連結したボタン, 選択ボタン,
};

mod アイコン {
    use sengen_egui::アイコン;

    pub const 見本: アイコン = アイコン::svgの本文から作る(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2"><path d="M4 12h16"/></svg>"##,
    );
}

#[test]
fn ボタンは描き手の図形を文字より先に描き_eguiの地を描かない() {
    let eguiの本体 = 描き手を適用した本体();
    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        ボタン("押す", ()).into()
    });
    assert_eq!(塗った矩形の位置(&図形list, ボタンの色).len(), 1);
    assert!(描き手の図形が文字より先にあるか(
        &図形list,
        ボタンの色,
        "押す"
    ));
    assert!(塗った矩形の位置(&図形list, eguiのボタンの面の色(&eguiの本体)).is_empty());
}

#[test]
fn アイコンだけのボタンはアイコンのボタンの種類で描き手を呼ぶ() {
    let eguiの本体 = 描き手を適用した本体();
    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        アイコンのボタン(&アイコン::見本, ()).into()
    });
    assert_eq!(塗った矩形の位置(&図形list, アイコンのボタンの色).len(), 1);
    assert!(塗った矩形の位置(&図形list, ボタンの色).is_empty());
}

#[test]
fn 選択ボタンはボタンの種類で描き手を呼び_選ばれているを状態に載せる() {
    let eguiの本体 = 描き手を適用した本体();
    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        縦に並べる(子![
            選択ボタン("甲", true, ()),
            選択ボタン("乙", false, ())
        ])
    });
    let ボタンの矩形 = 塗った矩形の位置(&図形list, ボタンの色);
    let 選ばれている矩形 = 塗った矩形の位置(&図形list, 選ばれている部品の色);
    assert_eq!(ボタンの矩形.len(), 2);
    assert_eq!(選ばれている矩形, vec![ボタンの矩形[0]]);
    assert!(塗った矩形の位置(&図形list, eguiの選択の色(&eguiの本体)).is_empty());
}

#[test]
fn スタイルで指定した背景色は_eguiへ渡さず描き手へ渡す() {
    let eguiの本体 = 描き手を適用した本体();
    let 赤 = egui::Color32::from_rgb(200, 30, 30);
    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        ボタン("押す", ())
            .装飾(スタイル {
                背景色: Some(赤),
                ..スタイル::無指定
            })
            .into()
    });
    assert_eq!(塗った矩形の位置(&図形list, ボタンの色).len(), 1);
    assert!(塗った矩形の位置(&図形list, 赤).is_empty());
}

#[test]
fn チェックボックスはチェックの箱の矩形で描き手を呼ぶ() {
    let eguiの本体 = 描き手を適用した本体();
    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        チェックボックス("入れる", true, |_| ()).into()
    });
    let 箱 = 塗った矩形の位置(&図形list, チェックの箱の色);
    assert_eq!(箱.len(), 1);
    let 箱の幅 = 箱[0].width();
    assert!((箱の幅 - eguiの本体.style().spacing.icon_width).abs() < 0.01);
    assert!(描き手の図形が文字より先にあるか(
        &図形list,
        チェックの箱の色,
        "入れる"
    ));
    assert!(塗った矩形の位置(&図形list, eguiのボタンの面の色(&eguiの本体)).is_empty());
}

#[test]
fn モーダルはダイアログの種類で描き手を呼び_図形を中身より先に描く() {
    let eguiの本体 = 描き手を適用した本体();
    let 木を組む =
        || -> ノード<()> { モーダル("覆い", true, 子![文字表示("本文")]).into() };
    let 図形list = 描いた図形(&eguiの本体, &木を組む);
    let ダイアログの矩形 = 塗った矩形の位置(&図形list, ダイアログの色);
    assert_eq!(ダイアログの矩形.len(), 1);
    assert!(描き手の図形が文字より先にあるか(
        &図形list,
        ダイアログの色,
        "本文"
    ));
    assert!(ダイアログの矩形[0].width() > 0.0 && ダイアログの矩形[0].height() > 0.0);
}

#[test]
fn 連結したボタンは群の全体の矩形と項目ごとの矩形を描き手へ渡す() {
    let eguiの本体 = 描き手を適用した本体();
    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        連結したボタン(vec![ボタン("前", ()), ボタン("再生", ()), ボタン("次", ())]).into()
    });
    let 群 = 塗った矩形の位置(&図形list, 連結したボタンの色);
    let 項目 = 塗った矩形の位置(&図形list, 選ばれていない項目の色);
    assert_eq!(群.len(), 1);
    assert_eq!(項目.len(), 3);
    assert!(項目.iter().all(|矩形| 群[0].contains_rect(*矩形)));
    assert!((項目[0].right() - 項目[1].left()).abs() < 0.01);
    assert!((項目[1].right() - 項目[2].left()).abs() < 0.01);
    assert!(描き手の図形が文字より先にあるか(
        &図形list,
        連結したボタンの色,
        "再生"
    ));
    assert!(塗った矩形の位置(&図形list, eguiのボタンの面の色(&eguiの本体)).is_empty());
}

#[test]
fn 切り替えの群は項目ごとの選ばれているを描き手へ渡す() {
    let eguiの本体 = 描き手を適用した本体();
    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        切り替えの群(vec![
            選択ボタン("甲", false, ()),
            選択ボタン("乙", true, ()),
            選択ボタン("丙", false, ()),
        ])
        .into()
    });
    let 群 = 塗った矩形の位置(&図形list, 切り替えの群の色);
    let 選ばれている = 塗った矩形の位置(&図形list, 選ばれている項目の色);
    let 選ばれていない = 塗った矩形の位置(&図形list, 選ばれていない項目の色);
    assert_eq!(群.len(), 1);
    assert_eq!(選ばれている.len(), 1);
    assert_eq!(選ばれていない.len(), 2);
    assert!(選ばれている[0].left() > 選ばれていない[0].left());
    assert!(選ばれている[0].right() < 選ばれていない[1].right());
}

fn 縦に並べる(子一覧: Vec<ノード<()>>) -> ノード<()> {
    sengen_egui::縦積み(子一覧).into()
}

fn eguiの選択の色(eguiの本体: &egui::Context) -> egui::Color32 {
    eguiの本体.style().visuals.selection.bg_fill
}
