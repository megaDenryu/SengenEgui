/// @contract `文字の上` が効くのは、アイコンと文字の両方を描けるときだけである。片方だけのときは、どちらでも同じ見た目になる。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum アイコンの置き場所Kind {
    #[default]
    文字の前,
    文字の上,
}
