//! @external egui の色選択は、色の面と色相などのスライダーのドラッグの終わりと打ち切りを外へ答えない。egui は Escape を押した描画の始めにドラッグ中の部品を手放すが、
//! 押下の出来事は入力に残す。そのため、押している間に色が変わった色選択の、押し始めの時刻と始める前の色を egui の一時記憶に置き、
//! 同じ押しの間の Escape を打ち切りと読む。
//! @coupled 利用する側は同じ Escape を入力から消すことがあるので、押下は消されない `RawInput` の出来事から読む。

#[derive(Clone, Copy)]
pub(super) struct 色のドラッグ {
    部品: egui::Id,
    押し始めの時刻: f64,
    段階: 色のドラッグの段階,
}

#[derive(Clone, Copy)]
enum 色のドラッグの段階 {
    色を変えている {
        始める前の色: egui::Color32,
    },
    取りやめた {
        描画の番号: u64,
        始める前の色: egui::Color32,
    },
}

#[derive(Clone, Copy)]
pub(super) enum 色選択の読み方 {
    変化を読む,
    取りやめる { 始める前の色: egui::Color32 },
    変化を読まない, // @purpose 打ち切った押しが続く間は、押したままのポインタと放した時の押下が色を変えうる
}

impl 色のドラッグ {
    fn 記憶の識別子() -> egui::Id {
        egui::Id::new("SengenEgui の色のドラッグ")
    }

    fn find(eguiの本体: &egui::Context) -> Option<Self> {
        eguiの本体.data(|記憶域| 記憶域.get_temp::<Self>(Self::記憶の識別子()))
    }

    fn write(self, eguiの本体: &egui::Context) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::記憶の識別子(), self));
    }

    fn 同じ押しが続いているか(self, eguiの本体: &egui::Context) -> bool {
        eguiの本体.input(|入力| 入力.pointer.press_start_time() == Some(self.押し始めの時刻))
    }

    fn find打ち切る前の色(self, eguiの本体: &egui::Context) -> Option<egui::Color32> {
        let 色のドラッグの段階::色を変えている { 始める前の色 } = self.段階
        else {
            return None;
        };
        let escapeを押した = eguiの本体.input(|入力| {
            入力.raw.events.iter().any(|出来事| {
                matches!(
                    出来事,
                    egui::Event::Key {
                        key: egui::Key::Escape,
                        pressed: true,
                        ..
                    }
                )
            })
        });
        (escapeを押した && self.同じ押しが続いているか(eguiの本体)).then_some(始める前の色)
    }

    /// @contract ボタンを押していない間の変化（キー入力）は覚えない。
    pub(super) fn 色が変わったら覚える(
        eguiの本体: &egui::Context,
        部品: egui::Id,
        始める前の色: egui::Color32,
    ) {
        let Some(押し始めの時刻) = eguiの本体.input(|入力| 入力.pointer.press_start_time())
        else {
            return;
        };
        let 覚え済み = Self::find(eguiの本体)
            .is_some_and(|前| 前.部品 == 部品 && 前.押し始めの時刻 == 押し始めの時刻);
        if !覚え済み {
            Self {
                部品,
                押し始めの時刻,
                段階: 色のドラッグの段階::色を変えている { 始める前の色 },
            }
            .write(eguiの本体);
        }
    }

    /// @contract `部品` を描く前に呼ぶ。打ち切る描画では、色の編集画面が閉じないように Escape を入力から消す。
    pub(super) fn take読み方(
        eguiの本体: &egui::Context,
        部品: egui::Id,
    ) -> 色選択の読み方 {
        let Some(前) = Self::find(eguiの本体).filter(|前| 前.部品 == 部品) else {
            return 色選択の読み方::変化を読む;
        };
        if let Some(始める前の色) = 前.find打ち切る前の色(eguiの本体) {
            eguiの本体.input_mut(|入力| 入力.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            let 描画の番号 = eguiの本体.cumulative_frame_nr();
            Self {
                段階: 色のドラッグの段階::取りやめた {
                    描画の番号,
                    始める前の色,
                },
                ..前
            }
            .write(eguiの本体);
            return 色選択の読み方::取りやめる { 始める前の色 };
        }
        let 新しく押した = eguiの本体.input(|入力| 入力.pointer.any_pressed());
        let 放した = eguiの本体.input(|入力| 入力.pointer.any_released());
        match 前.段階 {
            // @external egui は同じ描画を捨てて描き直すとき、出来事を最初の回にだけ渡す。描き直した回も同じ答えにしないと、取りやめの応答が捨てた回と一緒に失われる。
            色のドラッグの段階::取りやめた {
                描画の番号,
                始める前の色,
            } if 描画の番号 == eguiの本体.cumulative_frame_nr() => {
                色選択の読み方::取りやめる { 始める前の色 }
            }
            色のドラッグの段階::取りやめた { .. }
                if !新しく押した
                    && (放した || 前.同じ押しが続いているか(eguiの本体)) =>
            {
                色選択の読み方::変化を読まない
            }
            _ => 色選択の読み方::変化を読む,
        }
    }

    /// @contract 色選択を描く前でも後でも、同じ描画の中では同じ答えになる。
    pub(super) fn この描画で取りやめられたか(eguiの本体: &egui::Context) -> bool {
        Self::find(eguiの本体).is_some_and(|前| match 前.段階 {
            色のドラッグの段階::色を変えている { .. } => {
                前.find打ち切る前の色(eguiの本体).is_some()
            }
            色のドラッグの段階::取りやめた {
                描画の番号, ..
            } => 描画の番号 == eguiの本体.cumulative_frame_nr(),
        })
    }
}
