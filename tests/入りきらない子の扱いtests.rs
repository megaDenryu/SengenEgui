//! 幅の足りない横並びで、入りきらない子の扱いに「末尾をメニューにまとめる」を選んだときの描いた結果を検査する。
//! 入りきらない子は、「…」のメニューに入る。メニューの項目は、並びに置いたときと同じ読み上げの名前を持ち、押すと同じ応答を発する。
//!
//! 観測するのは、egui が描いた文字の図形・egui の出力の読み上げの出来事・発した応答だけである。

use sengen_egui::{
    ノード, ボタン, 子, 横並び, 横並びの入りきらない子の扱い, 画素
};

/// 応答とは、ボタンを押して発する値のことである。
#[derive(Clone, Debug, PartialEq)]
enum 応答 {
    開く,
    保存する,
    名前を付けて保存する,
    取り消す,
}

const 入りきらない末尾のボタンの文字: &str = "取り消す";
const まとめたメニューの文字: &str = "…";

/// 幅120に4つのボタンを並べる。ボタンの文字は、前の3つで幅120を超える長さにする。
fn 幅の足りない横並び() -> ノード<応答> {
    横並び(子![
        ボタン("開く", 応答::開く),
        ボタン("保存する", 応答::保存する),
        ボタン("名前を付けて保存する", 応答::名前を付けて保存する),
        ボタン(入りきらない末尾のボタンの文字, 応答::取り消す),
    ])
    .幅(画素(120.0))
    .入りきらない子の扱いを選ぶ(横並びの入りきらない子の扱い::末尾をメニューにまとめる)
    .into()
}

/// 1フレーム描いて、発した応答と egui の出力を返す。
fn 描く(
    eguiの本体: &egui::Context, 出来事: Vec<egui::Event>
) -> (Vec<応答>, egui::FullOutput) {
    let mut 応答の一覧 = Vec::new();
    let 入力 = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(600.0, 400.0),
        )),
        events: 出来事,
        ..Default::default()
    };
    let 出力 = eguiの本体.run(入力, |eguiの本体| {
        egui::CentralPanel::default().show(eguiの本体, |ui| {
            let _ = 幅の足りない横並び().描画する(ui, &mut 応答の一覧);
        });
    });
    (応答の一覧, 出力)
}

/// 出力の図形の中で、指定の文字列をそのまま描いた文字の中心。
fn 文字の中心(出力: &egui::FullOutput, 文字列: &str) -> Option<egui::Pos2> {
    出力
        .shapes
        .iter()
        .find_map(|切り抜いた図形| 図形の文字の中心(&切り抜いた図形.shape, 文字列))
}

fn 図形の文字の中心(図形: &egui::Shape, 文字列: &str) -> Option<egui::Pos2> {
    match 図形 {
        egui::Shape::Text(文字の図形) if 文字の図形.galley.text() == 文字列 => {
            Some(文字の図形.visual_bounding_rect().center())
        }
        egui::Shape::Vec(図形一覧) => {
            図形一覧.iter().find_map(|中| 図形の文字の中心(中, 文字列))
        }
        _ => None,
    }
}

/// 位置を左クリックする(動かして押す・放す)2フレームを描き、発した応答と読み上げの出来事を返す。
fn 左クリックする(
    eguiの本体: &egui::Context,
    位置: egui::Pos2,
) -> (Vec<応答>, Vec<egui::output::OutputEvent>) {
    let ボタンの出来事 = |押した: bool| egui::Event::PointerButton {
        pos: 位置,
        button: egui::PointerButton::Primary,
        pressed: 押した,
        modifiers: egui::Modifiers::default(),
    };
    let (mut 応答の一覧, 押した出力) = 描く(
        eguiの本体,
        vec![egui::Event::PointerMoved(位置), ボタンの出来事(true)],
    );
    let (放した応答, 放した出力) = 描く(eguiの本体, vec![ボタンの出来事(false)]);
    応答の一覧.extend(放した応答);
    let mut 出来事の一覧 = 押した出力.platform_output.events;
    出来事の一覧.extend(放した出力.platform_output.events);
    (応答の一覧, 出来事の一覧)
}

#[test]
fn 幅の足りない横並びで末尾をメニューにまとめると入りきらない子がメニューに同じ読み上げの名前で入り押すと同じ応答を発する()
 {
    let eguiの本体 = egui::Context::default();
    let mut 出力 = 描く(&eguiの本体, vec![]).1;
    for _ in 0..2 {
        出力 = 描く(&eguiの本体, vec![]).1;
    }
    assert!(
        文字の中心(&出力, 入りきらない末尾のボタンの文字).is_none(),
        "入りきらない子が、メニューを開く前に並びへ描かれた"
    );
    let Some(メニューのボタンの中心) = 文字の中心(&出力, まとめたメニューの文字)
    else {
        panic!("入りきらない子をまとめる「…」のボタンが描かれていない");
    };
    let _ = 左クリックする(&eguiの本体, メニューのボタンの中心);
    for _ in 0..2 {
        出力 = 描く(&eguiの本体, vec![]).1;
    }
    let Some(項目の中心) = 文字の中心(&出力, 入りきらない末尾のボタンの文字)
    else {
        panic!("メニューを開いても、入りきらない子が項目として描かれていない");
    };
    let (応答の一覧, 出来事の一覧) = 左クリックする(&eguiの本体, 項目の中心);
    assert_eq!(応答の一覧, vec![応答::取り消す]);
    assert!(
        出来事の一覧.iter().any(|出来事| matches!(
            出来事,
            egui::output::OutputEvent::Clicked(情報) if 情報.label.as_deref() == Some(入りきらない末尾のボタンの文字)
        )),
        "押した項目の読み上げの名前が、並びに置いたボタンの文字と違う: {出来事の一覧:?}"
    );
}
