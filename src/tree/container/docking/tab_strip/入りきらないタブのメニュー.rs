//! タブの帯に入りきらないタブを、「…」のボタンで開くメニューへまとめる。並べるタブの数を決め、まとめたタブのメニューを描く。
//! メニューの項目は、題名を文字とするボタンなので、タブと同じ読み上げの名前を持つ。押すと、そのタブを押したときと同じ、前に出す出来事になる。

use super::super::タブを足す印を描く;
use super::super::枠の描き手def::枠の描き手;
use super::入りきらないタブの扱いdef::入りきらないタブの扱い;
use super::{タブの出来事, タブの帯, 末尾のボタンの幅};
use crate::measure::論理画素;
use crate::panel_layout::{パネルの識別子, 枠};
use crate::theme::押せる部品の上のカーソル;
use crate::tree::container::メニューにまとめる詰め込みdef::メニューにまとめる詰め込み;
use crate::tree::container::メニューを開くボタンを描く::メニューの印;
use crate::tree::container::置き終えた位置def::置き終えた位置;
use crate::tree::container::説明つきの印のアイコンdef::説明つきの印のアイコン;
use crate::tree::読み上げの名前def::読み上げの名前;

const まとめたメニューの文字: &str = "…";

impl<'描画, M, P: パネルの識別子> タブの帯<'描画, M, P> {
    // 帯の幅に並べるタブの数。切り取る扱いのときと、全部が入るときは、タブの数を返す。
    // 入りきらないときは、前から足していき、「…」のボタンがタブの直後に残る幅まで並べる。
    pub(super) fn calc並べるタブの数(
        &self, ui: &egui::Ui, タブの矩形: egui::Rect
    ) -> usize {
        let 枠: &'描画 枠<P> = self.枠;
        let 全部の数 = 枠.タブ().len();
        if self.帯の指定.入りきらないタブの扱い == 入りきらないタブの扱い::切り取る
        {
            return 全部の数;
        }
        let 間隔 = self.枠の描き手.枠の寸法().タブの間隔().eguiへ渡す値();
        let 使える幅 = タブの矩形.right() - self.矩形.left();
        let 幅list: Vec<f32> = 枠
            .タブ()
            .iter()
            .map(|パネル| {
                self.タブを作る(パネル, self.矩形.left(), タブの矩形)
                    .幅を測る(ui, ui.painter())
            })
            .collect();
        let mut 右端 = 0.0;
        let mut 置き終えた位置list = Vec::with_capacity(幅list.len());
        for (番号, 幅) in 幅list.into_iter().enumerate() {
            右端 += if 番号 > 0 { 間隔 } else { 0.0 } + 幅;
            let 位置 = 論理画素::生成する(右端);
            置き終えた位置list.push(置き終えた位置 {
                子の終わり: 位置,
                次に置く位置: 位置,
            });
        }
        メニューにまとめる詰め込み {
            メニューのボタンの幅: 論理画素::生成する(末尾のボタンの幅),
            使える幅: 論理画素::生成する(使える幅),
        }
        .calc並べる数(&置き終えた位置list)
    }

    // 並べなかったタブを、「…」のボタンで開くメニューへまとめて描き、メニューの項目を押した出来事を返す。ボタンは矩形に置く。
    pub(super) fn まとめたタブのメニューを描く(
        &self,
        ui: &mut egui::Ui,
        矩形: egui::Rect,
        並べた数: usize,
    ) -> Vec<タブの出来事<P>> {
        let まとめたタブ: Vec<(&P, &str)> = self
            .枠
            .タブ()
            .iter()
            .skip(並べた数)
            .map(|パネル| (パネル, self.中身.題名(パネル)))
            .collect();
        メニューを描く(
            ui,
            self.部品の識別子.with("まとめたタブのメニュー"),
            矩形,
            &まとめたタブ,
            self.枠の描き手,
            self.帯の指定.印のアイコン.まとめたタブのメニュー.as_ref(),
        )
    }
}

fn メニューを描く<P: パネルの識別子>(
    ui: &mut egui::Ui,
    識別子: egui::Id,
    矩形: egui::Rect,
    まとめたタブ: &[(&P, &str)],
    描き手: &dyn 枠の描き手<P>,
    印のアイコン: Option<&説明つきの印のアイコン>,
) -> Vec<タブの出来事<P>> {
    let mut 出来事list = Vec::new();
    let mut 内側 = ui.new_child(egui::UiBuilder::new().id_salt(識別子).max_rect(矩形));
    内側.set_clip_rect(矩形.intersect(ui.clip_rect()));
    let ボタン = タブを足す印を描く::ボタンを描く(
        &mut 内側,
        矩形,
        描き手,
        印のアイコン.map_or(
            メニューの印::文字(まとめたメニューの文字),
            メニューの印::アイコン,
        ),
    );
    let ボタン = match 印のアイコン {
        Some(印) => {
            読み上げの名前::新規(&*印.説明).反応へ付ける(&ボタン, egui::WidgetType::Button);
            ボタン.on_hover_text(印.説明.to_string())
        }
        None => ボタン,
    };
    押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(&内側, &ボタン);
    egui::Popup::menu(&ボタン).show(|メニュー| {
        for (パネル, 題名) in まとめたタブ {
            let 項目の反応 = メニュー.button(*題名);
            押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(メニュー, &項目の反応);
            if 項目の反応.clicked() {
                出来事list.push(タブの出来事::前に出した((*パネル).clone()));
                メニュー.close();
                break;
            }
        }
    });
    出来事list
}
