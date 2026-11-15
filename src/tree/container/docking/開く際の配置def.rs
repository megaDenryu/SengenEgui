//! 開く際の位置と最小の枠から、OS へ渡す位置と大きさを計算する。手続きの段階と一時記憶は持たない。

use super::os_window::OSのウインドウの様子;
use crate::measure::縦横の論理画素;
use crate::panel_layout::{ウインドウの位置と大きさ, ウインドウの出し方};

// 開く際の配置とは、保存する位置と大きさと、最大化の前に使う最小の大きさの組のことである。
#[derive(Clone, Copy)]
pub(super) struct 開く際の配置 {
    位置と大きさ: ウインドウの位置と大きさ,
    最小の大きさ: 縦横の論理画素,
}

// 開く際の命令とは、位置だけの設定か、小さい枠を置いて最大化する設定のことである。
#[derive(Clone, Copy)]
pub(super) enum 開く際の命令 {
    位置の設定(縦横の論理画素),
    最大化の設定 {
        外側の左上: 縦横の論理画素,
        中の大きさ: 縦横の論理画素,
    },
}

impl 開く際の配置 {
    pub(super) fn new(
        位置と大きさ: ウインドウの位置と大きさ,
        最小の大きさ: 縦横の論理画素,
    ) -> Self {
        Self {
            位置と大きさ,
            最小の大きさ,
        }
    }

    pub(super) fn 置き直すことが無いか(self) -> bool {
        self.位置と大きさ.外側の左上の物理画素().is_none()
            && self.位置と大きさ.出し方()
                == ウインドウの出し方::位置と大きさのとおり
    }

    // 最大化の前の枠は中心を目的の点へ合わせる。通常の位置の設定では最大化の有無が不明でも進める。
    pub(super) fn calc命令(
        self, 様子: &OSのウインドウの様子
    ) -> Option<開く際の命令> {
        let 最大化するか = self.位置と大きさ.出し方() == ウインドウの出し方::最大化;
        if 様子.最大化しているか == Some(true)
            || 様子.最小化しているか == Some(true)
            || (最大化するか && 様子.最大化しているか != Some(false))
        {
            return None;
        }
        let 論理画素あたりの物理画素数 = 様子.論理画素あたりの物理画素数?;
        let (外側, 中) = 様子.外側と中の矩形?;
        let 左上 = self
            .位置と大きさ
            .外側の左上の物理画素()
            .map(|点| 点.論理画素の位置(論理画素あたりの物理画素数));
        if !最大化するか {
            return 左上.map(開く際の命令::位置の設定);
        }
        let 枠の余白 = (外側.size() - 中.size()).max(egui::Vec2::ZERO);
        let 中心 = 左上.map_or(外側.min, |点| 点.eguiの位置へ渡す値());
        let 外側の左上 = 縦横の論理画素::eguiの大きさから作る(
            中心.to_vec2() - (self.最小の大きさ.eguiへ渡す値() + 枠の余白) * 0.5,
        );
        Some(開く際の命令::最大化の設定 {
            外側の左上,
            中の大きさ: self.最小の大きさ,
        })
    }
}

impl 開く際の命令 {
    pub(super) fn 最大化の前の中の大きさ(&self) -> Option<縦横の論理画素> {
        match self {
            Self::位置の設定(_) => None,
            Self::最大化の設定 {
                中の大きさ, ..
            } => Some(*中の大きさ),
        }
    }

    // 命令を送る手続きは、段階の遷移から分ける。大きさ・位置・最大化の順をここで保証する。
    pub(super) fn 送る(self, eguiの本体: &egui::Context) {
        let 外側の左上 = match self {
            Self::位置の設定(左上) => 左上,
            Self::最大化の設定 {
                外側の左上,
                中の大きさ,
            } => {
                eguiの本体
                    .send_viewport_cmd(egui::ViewportCommand::InnerSize(中の大きさ.eguiへ渡す値()));
                外側の左上
            }
        };
        eguiの本体.send_viewport_cmd(egui::ViewportCommand::OuterPosition(
            外側の左上.eguiの位置へ渡す値(),
        ));
        if matches!(self, Self::最大化の設定 { .. }) {
            eguiの本体.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
    }
}
