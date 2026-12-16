//! 押すと子の一覧を吹き出しで開くメニューのボタンを描く。メニューと、入りきらない子をまとめる「…」のメニューが使う。
//! 開いたメニューの中の部品が応答を発したら、そのフレームでメニューを閉じる。
//! ボタンの描き方は部品の描き手に任せ、描き手が当たっていないときは egui が描く。
//! ボタンの印は、字かアイコンである。アイコンのときは、アイコンだけのボタンとして描き、説明をポインタが乗ると出す。

use crate::icon::アイコン;
use crate::theme::押せる部品の上のカーソル;
use crate::tree::input::印のボタンの土台を組む;
use crate::tree::{ノード, 子を順に描画する};
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の種類, 部品の面を消す,
};

/// メニューの印とは、メニューを開くボタンに描く印の、字かアイコンかの区別のことである。
/// アイコンだけのボタンは文字を持たず意味が読めないため、アイコンの印は説明を必ず持つ。
#[derive(Clone, Copy)]
pub(super) enum メニューの印<'a> {
    /// 表示文字列をボタンの字にする。
    文字(&'a str),
    /// アイコンだけのボタンにする。説明は、ポインタが乗ると出る。
    アイコン { アイコン: アイコン, 説明: &'a str },
}

/// 組んだ印とは、メニューの印から、egui のボタンの土台まで組んだ値のことである。アイコンの土台は、アイコンを描けなかった理由の文も持つ。
enum 組んだ印<'a> {
    文字(&'a str),
    アイコン {
        土台: Box<egui::Button<'static>>,
        説明: &'a str,
        理由: Option<String>,
    },
}

impl<'a> メニューの印<'a> {
    fn 組む(self, ui: &egui::Ui) -> 組んだ印<'a> {
        match self {
            Self::文字(文字) => 組んだ印::文字(文字),
            Self::アイコン { アイコン, 説明 } => {
                let (土台, 理由) = 印のボタンの土台を組む(ui, "", Some(アイコン));
                組んだ印::アイコン { 土台: Box::new(土台), 説明, 理由 }
            }
        }
    }
}

impl 組んだ印<'_> {
    /// ポインタが乗ったときに出す文。アイコンの印だけが持つ。アイコンを描けなかったときは、説明の後ろに理由を続ける。
    fn 出す説明(&self) -> Option<String> {
        match self {
            Self::文字(_) => None,
            Self::アイコン { 説明, 理由, .. } => Some(match 理由 {
                Some(理由) => format!("{説明}\n{理由}"),
                None => (*説明).to_string(),
            }),
        }
    }
}

/// 印のボタンを置き、押すと子の一覧を開く。ボタンの応答を返す。
pub(super) fn メニューを開くボタンを描く<M: Clone>(
    印: メニューの印<'_>,
    子一覧: &[ノード<M>],
    ui: &mut egui::Ui,
    発行した応答: &mut Vec<M>,
) -> egui::Response {
    let 場所 = 取った場所::取る(ui);
    let 組んだ = 印.組む(ui);
    let 出す説明 = 組んだ.出す説明();
    let 描く = |ui: &mut egui::Ui| {
        let 中身 = |内側: &mut egui::Ui| {
            let 開く前の件数 = 発行した応答.len();
            子を順に描画する(子一覧, 内側, 発行した応答);
            if 発行した応答.len() > 開く前の件数 {
                内側.close();
            }
        };
        match 組んだ {
            組んだ印::文字(文字) => ui.menu_button(文字, 中身),
            組んだ印::アイコン { 土台, .. } => アイコンのメニューボタンを描く(ui, *土台, 中身),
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
    match 出す説明 {
        Some(文) => 結果.response.on_hover_text(文),
        None => 結果.response,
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
