//! @external egui の色の編集画面は、中のドラッグを放したことも、数の欄を確定したことも、外へ答えない。そのため、まだ知らせていない色の変化を egui の一時記憶に置き、
//! ポインタを押して変えた分は放した描画を、ほかの分は変えた時の焦点の持ち主から焦点が離れた描画を、操作の終わりと読む。画面が閉じた描画も終わりと読む。

use super::色の操作の終わりの待ち方kind::色の操作の終わりの待ち方Kind;

/// この描画で色選択に起きたこと。
/// @contract `変えた` の前の色と後の色は違う。
#[derive(Clone, Copy)]
pub(super) enum この描画の色の出来事Kind {
    変化なし,
    変えた {
        前の色: egui::Color32,
        後の色: egui::Color32,
    },
    打ち切った {
        始める前の色: egui::Color32,
    },
}

#[derive(Clone, Copy)]
pub(super) struct まだ知らせていない色の変化 {
    始める前の色: egui::Color32,
    今の色: egui::Color32,
    待ち方: 色の操作の終わりの待ち方Kind,
    描いた描画の番号: u64,
}

impl まだ知らせていない色の変化 {
    fn 記憶の識別子(部品: egui::Id) -> egui::Id {
        部品.with("SengenEgui の色の操作の終わり")
    }

    /// @contract 直前の描画で描かなかった色選択の覚えは捨てる。同じ識別子を別の色選択が引き継いで、違う色を知らせないためである。
    fn find(eguiの本体: &egui::Context, 部品: egui::Id) -> Option<Self> {
        let 描画の番号 = eguiの本体.cumulative_frame_nr();
        eguiの本体
            .data(|記憶域| 記憶域.get_temp::<Self>(Self::記憶の識別子(部品)))
            .filter(|覚え| 覚え.描いた描画の番号 + 1 >= 描画の番号)
    }

    fn apply出来事(
        覚え: Option<Self>,
        出来事: この描画の色の出来事Kind,
        待ち方: 色の操作の終わりの待ち方Kind,
    ) -> Option<Self> {
        match 出来事 {
            この描画の色の出来事Kind::変化なし => 覚え,
            この描画の色の出来事Kind::変えた {
                前の色, 後の色
            } => Some(Self {
                始める前の色: 覚え.map_or(前の色, |覚え| 覚え.始める前の色),
                今の色: 後の色,
                待ち方,
                描いた描画の番号: 0,
            }),
            // @contract 打ち切ったドラッグより前にまだ知らせていない変化(数の欄へ打った色など)は、打ち切っても残る。
            この描画の色の出来事Kind::打ち切った { 始める前の色 } => 覚え
                .filter(|覚え| 覚え.始める前の色 != 始める前の色)
                .map(|覚え| Self {
                    今の色: 始める前の色,
                    待ち方,
                    ..覚え
                }),
        }
    }

    /// @contract 色選択を描いた直後に、描画ごとに1回呼ぶ。操作が終わった描画で、知らせる色を返して覚えを捨てる。
    pub(super) fn take知らせる色(
        eguiの本体: &egui::Context,
        部品: egui::Id,
        画面の識別子: egui::Id,
        出来事: この描画の色の出来事Kind,
    ) -> Option<egui::Color32> {
        let 覚え = Self::apply出来事(
            Self::find(eguiの本体, 部品),
            出来事,
            色の操作の終わりの待ち方Kind::from今の描画(eguiの本体),
        );
        let 識別子 = Self::記憶の識別子(部品);
        match 覚え {
            Some(覚え)
                if egui::Popup::is_id_open(eguiの本体, 画面の識別子)
                    && !覚え.待ち方.終わったか(eguiの本体) =>
            {
                let 覚え = Self {
                    描いた描画の番号: eguiの本体.cumulative_frame_nr(),
                    ..覚え
                };
                eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(識別子, 覚え));
                None
            }
            覚え => {
                eguiの本体.data_mut(|記憶域| 記憶域.remove::<Self>(識別子));
                覚え.map(|覚え| 覚え.今の色)
            }
        }
    }
}
