//! @external egui 0.32.3 の `DragValue` は、直接入力の欄が焦点を失うとき、打っていなくても欄に出ていた字（桁を丸めた値）を読み直して値にする。
//! @external 打ったかを egui は答えないので、焦点を持つ間の変化の印と、egui が欄の識別子の一時記憶に置く欄の字で見分ける。

/// 直接入力の経過とは、数の欄が焦点を持つ間に、打ったかの記録のことである。
#[derive(Clone)]
pub(super) enum 直接入力の経過 {
    打っていない {
        始めに出ていた字: Option<String>,
    },
    打った,
}

impl Default for 直接入力の経過 {
    /// 焦点を持ち始めたときの、まだ欄の字を読めていない経過。
    fn default() -> Self {
        Self::打っていない {
            始めに出ていた字: None,
        }
    }
}

impl 直接入力の経過 {
    /// 数の欄が egui の焦点を持つか。別の OS のウインドウへ移っている間も、欄は直接入力のまま焦点を持つ。
    /// @external `Response::has_focus` は OS のウインドウが焦点を失うと偽になるので、欄の編集が続いているかには使えない。
    pub(super) fn 欄が焦点を持つか(eguiの本体: &egui::Context, 欄: egui::Id) -> bool {
        eguiの本体.memory(|記憶| 記憶.has_focus(欄))
    }

    /// この描画が、打たずに欄を離れた描画か。焦点を持つ間の経過を覚えるので、欄を描くたびに呼ぶ。
    pub(super) fn 打たずに離れたか(
        eguiの本体: &egui::Context,
        反応: &egui::Response,
    ) -> bool {
        let 記憶の識別子 = Self::記憶の識別子(反応.id);
        let 欄の字 = eguiの本体.data(|記憶域| 記憶域.get_temp::<String>(反応.id));
        let 前の経過 = eguiの本体.data_mut(|記憶域| 記憶域.remove_temp::<Self>(記憶の識別子));
        if Self::欄が焦点を持つか(eguiの本体, 反応.id) {
            let 経過 = 前の経過
                .unwrap_or_default()
                .apply焦点を持つ描画(反応.changed(), 欄の字);
            eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(記憶の識別子, 経過));
            return false;
        }
        反応.lost_focus() && 前の経過.is_some_and(|経過| 経過.打っていないままか(欄の字))
    }

    /// @contract 字を作り直した後は、打っていない経過へ戻る。戻さないと、欄を離れたときに、丸めた字が値になる。
    /// @external egui 0.32.3 の `DragValue` は、矢印キーと読み上げの道具で変えた値を、範囲へ収める前に字にして覚える。残すと、端で押したときに範囲の外の数が出続ける。
    pub(super) fn 欄の字を値から作り直させる(
        eguiの本体: &egui::Context,
        欄: egui::Id,
    ) {
        if Self::欄が焦点を持つか(eguiの本体, 欄) {
            eguiの本体.data_mut(|記憶域| {
                記憶域.remove::<String>(欄);
                記憶域.insert_temp(Self::記憶の識別子(欄), Self::default());
            });
        }
    }

    fn 記憶の識別子(欄: egui::Id) -> egui::Id {
        欄.with("SengenEgui の直接入力の経過")
    }

    fn apply焦点を持つ描画(self, 変化の印: bool, 欄の字: Option<String>) -> Self {
        match self {
            Self::打っていない {
                始めに出ていた字
            } if !変化の印 => Self::打っていない {
                始めに出ていた字: 始めに出ていた字.or(欄の字),
            },
            _ => Self::打った,
        }
    }

    /// 欄を離れる描画に打鍵が重なると、その打鍵の変化の印は egui の読み直しの印と区別できないので、欄の字を比べる。
    fn 打っていないままか(&self, 離れるときの欄の字: Option<String>) -> bool {
        match self {
            Self::打っていない {
                始めに出ていた字
            } => 離れるときの欄の字.is_none_or(|字| 始めに出ていた字.as_ref() == Some(&字)),
            Self::打った => false,
        }
    }
}
