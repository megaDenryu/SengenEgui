//! 押すと子の一覧を吹き出しで開くメニューのボタンを描く。メニューと、入りきらない子をまとめる「…」のメニューが使う。
//! 開いたメニューの中の部品が応答を発したら、そのフレームでメニューを閉じる。
//! ボタンの描き方は部品の描き手に任せ、描き手が当たっていないときは egui が描く。
//! 開く場所がボタンの下でないときは、`区画の横へ開くメニューのボタンを描く` に任せる(小メニューは開く場所の指定に従わない)。
//! ボタンの印は、字かアイコンである。アイコンのときは、アイコンだけのボタンとして描き、説明を読み上げの名前にし、ポインタが乗ると(押せないときも)出す。

use crate::theme::押せる部品の上のカーソル;
use crate::tree::container::メニューの開く場所def::メニューの開く場所Kind;
use crate::tree::container::区画の横へ開くメニューのボタンを描く::区画の横へ開くメニューのボタンを描く;
use crate::tree::container::説明つきの印のアイコンdef::説明つきの印のアイコン;
use crate::tree::input::{
    前のアイコンの描画Error, 印のアイコンのボタンの土台を組む
};
use crate::tree::読み上げの名前def::読み上げの名前;
use crate::tree::{ノード, 子を順に描画する};
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の種類, 部品の面を消す,
};

/// メニューの印とは、メニューを開くボタンやタブの帯の小さなボタンに描く印の、字かアイコンかの区別のことである。
/// アイコンだけのボタンは文字を持たず意味が読めないため、アイコンの印は説明を必ず持つ。
#[derive(Clone, Copy)]
pub(super) enum メニューの印<'a> {
    /// 表示文字列をボタンの字にする。
    文字(&'a str),
    /// アイコンだけのボタンにする。説明は、読み上げの名前になり、ポインタが乗ると出る。
    アイコン(&'a 説明つきの印のアイコン),
}

/// 印のボタンを置き、押すと子の一覧を開く。ボタンの応答を返す。
pub(super) fn メニューを開くボタンを描く<M: Clone>(
    印: メニューの印<'_>,
    開く場所: メニューの開く場所Kind,
    子一覧: &[ノード<M>],
    ui: &mut egui::Ui,
    発行した応答: &mut Vec<M>,
) -> egui::Response {
    let 場所 = 取った場所::取る(ui);
    let mut 描けなかった理由: Option<前のアイコンの描画Error> = None;
    let mut 描く = |ui: &mut egui::Ui| {
        let 中身 = |内側: &mut egui::Ui| {
            let 開く前の件数 = 発行した応答.len();
            子を順に描画する(子一覧, 内側, 発行した応答);
            if 発行した応答.len() > 開く前の件数 {
                内側.close();
            }
        };
        let 横へ開くか =
            開く場所 == メニューの開く場所Kind::区画の横 && !egui::containers::menu::is_in_menu(ui);
        match 印 {
            メニューの印::文字(文字) if 横へ開くか => {
                区画の横へ開くメニューのボタンを描く(
                    ui,
                    egui::Button::new(文字),
                    中身,
                )
            }
            メニューの印::文字(文字) => ui.menu_button(文字, 中身),
            メニューの印::アイコン(印のアイコン) => {
                let (土台, 理由) = 印のアイコンのボタンの土台を組む(
                    ui,
                    &印のアイコン.アイコン,
                    印のアイコン.一辺指定,
                );
                描けなかった理由 = 理由;
                if 横へ開くか {
                    let 土台 = 土台.image_tint_follows_text_color(true);
                    区画の横へ開くメニューのボタンを描く(ui, 土台, 中身)
                } else {
                    アイコンのメニューボタンを描く(ui, 土台, 中身)
                }
            }
        }
    };
    let 結果 = if 場所.任せるか() {
        見た目を変えて描く(ui, 部品の面を消す, 描く)
    } else {
        描く(ui)
    };
    場所.反応から入れる(
        部品の種類::メニューを開くボタン,
        &結果.response,
        結果.inner.is_some(),
        指定された面::無し,
    );
    押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(ui, &結果.response);
    let 反応 = match 印 {
        メニューの印::文字(_) => 結果.response,
        メニューの印::アイコン(印のアイコン) => {
            let 説明 = 印のアイコン.説明.to_string();
            読み上げの名前::新規(説明.clone())
                .反応へ付ける(&結果.response, egui::WidgetType::Button);
            結果
                .response
                .on_hover_text(説明.clone())
                .on_disabled_hover_text(説明)
        }
    };
    match 描けなかった理由 {
        Some(理由) => 理由.反応へ付ける(反応),
        None => 反応,
    }
}

/// アイコンの土台を、メニューを開くボタンとして置く。メニューの中に置いたときは、egui の規則どおり、サブメニューを開くボタンになる。
/// アイコンの色は、egui のメニューの字と同じく、ボタンの状態に応じた文字の色に従う。
fn アイコンのメニューボタンを描く(
    ui: &mut egui::Ui,
    土台: egui::Button<'static>,
    中身: impl FnOnce(&mut egui::Ui),
) -> egui::InnerResponse<Option<()>> {
    let 土台 = 土台.image_tint_follows_text_color(true);
    let (反応, 中の結果) = if egui::containers::menu::is_in_menu(ui) {
        egui::containers::menu::SubMenuButton::from_button(
            土台.right_text(egui::containers::menu::SubMenuButton::RIGHT_ARROW),
        )
        .ui(ui, 中身)
    } else {
        egui::containers::menu::MenuButton::from_button(土台).ui(ui, 中身)
    };
    egui::InnerResponse::new(中の結果.map(|中| 中.inner), 反応)
}
