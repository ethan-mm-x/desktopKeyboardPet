use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PracticeMode {
    Feed,
    Tricky,
    Clean,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Segment {
    Literal { text: String },
    Pinyin { han: String, py: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentView {
    pub kind: String,
    pub text: String,
    pub han: Option<String>,
    pub py: Option<String>,
    pub typed: String,
    pub status: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypingSession {
    pub mode: PracticeMode,
    pub target: String,
    pub typed: String,
    pub segments: Vec<Segment>,
    /// Index of the current pinyin segment within `segments`
    pub active_seg: usize,
    /// Typed length inside the active pinyin segment
    pub active_typed: String,
    pub correct: u32,
    pub total: u32,
    pub finished: bool,
    pub poop_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypingView {
    pub mode: PracticeMode,
    pub target: String,
    pub typed: String,
    pub caret: usize,
    pub correct: u32,
    pub total: u32,
    pub accuracy: f64,
    pub progress: f64,
    pub finished: bool,
    pub expected_key: Option<String>,
    pub poop_id: Option<String>,
    pub segments: Vec<SegmentView>,
    pub active_anchor: Option<usize>,
    pub hint_pinyin: Option<String>,
}

const FEED_PROMPTS: &[&str] = &[
    "a soft bun for the pet",
    "fresh milk and berries",
    "type each letter carefully",
    "happy morning practice",
    "keep the food bowl full",
    "practice makes progress",
    "cute pet loves snacks",
    "focus on steady rhythm",
];

const CLEAN_PROMPTS: &[&str] = &[
    "clean",
    "scoop",
    "tidy up",
    "fresh air",
    "all clean",
];

/// (display parts as alternating literal / (han, py) ...)
/// Built via helper below from templates.
struct TrickyTemplate {
    parts: &'static [TrickyPart],
}

enum TrickyPart {
    Lit(&'static str),
    Py(&'static str, &'static str),
}

const TRICKY_TEMPLATES: &[TrickyTemplate] = &[
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("我要"),
            TrickyPart::Py("下载", "xiazai"),
            TrickyPart::Lit("这个"),
            TrickyPart::Py("文件", "wenjian"),
            TrickyPart::Lit("，再"),
            TrickyPart::Py("安装", "anzhuang"),
            TrickyPart::Lit("一次。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("请先"),
            TrickyPart::Py("登录", "denglu"),
            TrickyPart::Lit("，输入"),
            TrickyPart::Py("密码", "mima"),
            TrickyPart::Lit("和"),
            TrickyPart::Py("名字", "mingzi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("他"),
            TrickyPart::Py("已经", "yijing"),
            TrickyPart::Lit("在"),
            TrickyPart::Py("北京", "beijing"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("因为", "yinwei"),
            TrickyPart::Lit("工作太忙。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("这次"),
            TrickyPart::Py("成功", "chenggong"),
            TrickyPart::Lit("了，下次还要"),
            TrickyPart::Py("继续", "jixu"),
            TrickyPart::Lit("，不要"),
            TrickyPart::Py("放弃", "fangqi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("打开"),
            TrickyPart::Py("电脑", "diannao"),
            TrickyPart::Lit("，检查"),
            TrickyPart::Py("网络", "wangluo"),
            TrickyPart::Lit("和"),
            TrickyPart::Py("邮箱", "youxiang"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("把"),
            TrickyPart::Py("照片", "zhaopian"),
            TrickyPart::Lit("发到"),
            TrickyPart::Py("微信", "weixin"),
            TrickyPart::Lit("，再"),
            TrickyPart::Py("分享", "fenxiang"),
            TrickyPart::Lit("给同学。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("记得"),
            TrickyPart::Py("明天", "mingtian"),
            TrickyPart::Lit("带上"),
            TrickyPart::Py("钥匙", "yaoshi"),
            TrickyPart::Lit("和"),
            TrickyPart::Py("手机", "shouji"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("这个"),
            TrickyPart::Py("问题", "wenti"),
            TrickyPart::Lit("很"),
            TrickyPart::Py("简单", "jiandan"),
            TrickyPart::Lit("，只要"),
            TrickyPart::Py("认真", "renzhen"),
            TrickyPart::Lit("就行。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("先"),
            TrickyPart::Py("保存", "baocun"),
            TrickyPart::Lit("草稿，再"),
            TrickyPart::Py("发送", "fasong"),
            TrickyPart::Lit("，最后"),
            TrickyPart::Py("关闭", "guanbi"),
            TrickyPart::Lit("窗口。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("她的"),
            TrickyPart::Py("声音", "shengyin"),
            TrickyPart::Lit("很"),
            TrickyPart::Py("清楚", "qingchu"),
            TrickyPart::Lit("，说的是"),
            TrickyPart::Py("重要", "zhongyao"),
            TrickyPart::Lit("通知。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("周末去"),
            TrickyPart::Py("超市", "chaoshi"),
            TrickyPart::Lit("买"),
            TrickyPart::Py("水果", "shuiguo"),
            TrickyPart::Lit("和"),
            TrickyPart::Py("牛奶", "niunai"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("请"),
            TrickyPart::Py("确认", "queren"),
            TrickyPart::Lit("订单，填写"),
            TrickyPart::Py("地址", "dizhi"),
            TrickyPart::Lit("与"),
            TrickyPart::Py("电话", "dianhua"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("学习"),
            TrickyPart::Py("拼音", "pinyin"),
            TrickyPart::Lit("时，"),
            TrickyPart::Py("经常", "jingchang"),
            TrickyPart::Lit("会把"),
            TrickyPart::Py("顺序", "shunxu"),
            TrickyPart::Lit("打乱。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("把"),
            TrickyPart::Py("音乐", "yinyue"),
            TrickyPart::Lit("调小，专心"),
            TrickyPart::Py("工作", "gongzuo"),
            TrickyPart::Lit("，提高"),
            TrickyPart::Py("效率", "xiaolv"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("今天"),
            TrickyPart::Py("天气", "tianqi"),
            TrickyPart::Lit("不错，适合"),
            TrickyPart::Py("运动", "yundong"),
            TrickyPart::Lit("和"),
            TrickyPart::Py("散步", "sanbu"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("先"),
            TrickyPart::Py("连接", "lianjie"),
            TrickyPart::Lit("热点，再打开"),
            TrickyPart::Py("浏览器", "liulanqi"),
            TrickyPart::Lit("去"),
            TrickyPart::Py("搜索", "sousuo"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("这份"),
            TrickyPart::Py("报告", "baogao"),
            TrickyPart::Lit("需要"),
            TrickyPart::Py("修改", "xiugai"),
            TrickyPart::Lit("后才能"),
            TrickyPart::Py("提交", "tijiao"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("小朋友在"),
            TrickyPart::Py("学校", "xuexiao"),
            TrickyPart::Lit("学习"),
            TrickyPart::Py("汉语", "hanyu"),
            TrickyPart::Lit("和"),
            TrickyPart::Py("英语", "yingyu"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("出门前检查"),
            TrickyPart::Py("窗户", "chuanghu"),
            TrickyPart::Lit("、"),
            TrickyPart::Py("电源", "dianyuan"),
            TrickyPart::Lit("和"),
            TrickyPart::Py("煤气", "meiqi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("把"),
            TrickyPart::Py("数据", "shuju"),
            TrickyPart::Lit("备份到"),
            TrickyPart::Py("云端", "yunduan"),
            TrickyPart::Lit("，防止"),
            TrickyPart::Py("丢失", "diushi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("会议改到"),
            TrickyPart::Py("下午", "xiawu"),
            TrickyPart::Lit("，请准时"),
            TrickyPart::Py("参加", "canjia"),
            TrickyPart::Lit("并做好"),
            TrickyPart::Py("准备", "zhunbei"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("这道"),
            TrickyPart::Py("题目", "timu"),
            TrickyPart::Lit("有点"),
            TrickyPart::Py("困难", "kunnan"),
            TrickyPart::Lit("，需要"),
            TrickyPart::Py("耐心", "naixin"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("请把"),
            TrickyPart::Py("声音", "shengyin"),
            TrickyPart::Lit("调大一点，我听不太"),
            TrickyPart::Py("清楚", "qingchu"),
            TrickyPart::Lit("你的"),
            TrickyPart::Py("名字", "mingzi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("完成"),
            TrickyPart::Py("注册", "zhuce"),
            TrickyPart::Lit("后即可"),
            TrickyPart::Py("登录", "denglu"),
            TrickyPart::Lit("并"),
            TrickyPart::Py("下载", "xiazai"),
            TrickyPart::Lit("资料。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Lit("他把"),
            TrickyPart::Py("钥匙", "yaoshi"),
            TrickyPart::Lit("忘在"),
            TrickyPart::Py("家里", "jiali"),
            TrickyPart::Lit("，只好"),
            TrickyPart::Py("等待", "dengdai"),
            TrickyPart::Lit("家人。"),
        ],
    },
];

fn build_segments(template: &TrickyTemplate) -> (String, Vec<Segment>) {
    let mut display = String::new();
    let mut segs = Vec::new();
    for part in template.parts {
        match part {
            TrickyPart::Lit(t) => {
                display.push_str(t);
                segs.push(Segment::Literal {
                    text: (*t).to_string(),
                });
            }
            TrickyPart::Py(han, py) => {
                display.push_str(han);
                segs.push(Segment::Pinyin {
                    han: (*han).to_string(),
                    py: (*py).to_string(),
                });
            }
        }
    }
    (display, segs)
}

fn first_pinyin_index(segments: &[Segment]) -> usize {
    segments
        .iter()
        .position(|s| matches!(s, Segment::Pinyin { .. }))
        .unwrap_or(0)
}

fn pinyin_total_len(segments: &[Segment]) -> usize {
    segments
        .iter()
        .map(|s| match s {
            Segment::Pinyin { py, .. } => py.chars().count(),
            Segment::Literal { .. } => 0,
        })
        .sum()
}

fn next_pinyin_index(segments: &[Segment], from: usize) -> Option<usize> {
    segments
        .iter()
        .enumerate()
        .skip(from + 1)
        .find_map(|(i, s)| matches!(s, Segment::Pinyin { .. }).then_some(i))
}

impl TypingSession {
    pub fn new_feed() -> Self {
        let target = pick(FEED_PROMPTS).to_string();
        Self {
            mode: PracticeMode::Feed,
            target,
            typed: String::new(),
            segments: Vec::new(),
            active_seg: 0,
            active_typed: String::new(),
            correct: 0,
            total: 0,
            finished: false,
            poop_id: None,
        }
    }

    pub fn new_tricky() -> Self {
        let template = pick_tricky();
        let (display, segments) = build_segments(template);
        let active_seg = first_pinyin_index(&segments);
        Self {
            mode: PracticeMode::Tricky,
            target: display,
            typed: String::new(),
            segments,
            active_seg,
            active_typed: String::new(),
            correct: 0,
            total: 0,
            finished: false,
            poop_id: None,
        }
    }

    pub fn new_clean(poop_id: String) -> Self {
        let target = pick(CLEAN_PROMPTS).to_string();
        Self {
            mode: PracticeMode::Clean,
            target,
            typed: String::new(),
            segments: Vec::new(),
            active_seg: 0,
            active_typed: String::new(),
            correct: 0,
            total: 0,
            finished: false,
            poop_id: Some(poop_id),
        }
    }

    pub fn next_same_bank(&self) -> Self {
        match self.mode {
            PracticeMode::Feed => Self::new_feed(),
            PracticeMode::Tricky => Self::new_tricky(),
            PracticeMode::Clean => Self::new_clean(self.poop_id.clone().unwrap_or_default()),
        }
    }

    pub fn view(&self) -> TypingView {
        match self.mode {
            PracticeMode::Tricky => self.tricky_view(),
            _ => self.plain_view(),
        }
    }

    fn plain_view(&self) -> TypingView {
        let caret = self.typed.chars().count();
        let accuracy = if self.total == 0 {
            1.0
        } else {
            self.correct as f64 / self.total as f64
        };
        let target_len = self.target.chars().count().max(1);
        let progress = (caret as f64 / target_len as f64).min(1.0);
        let expected_key = self.target.chars().nth(caret).map(|c| {
            if c == ' ' {
                " ".to_string()
            } else {
                c.to_string()
            }
        });
        TypingView {
            mode: self.mode,
            target: self.target.clone(),
            typed: self.typed.clone(),
            caret,
            correct: self.correct,
            total: self.total,
            accuracy,
            progress,
            finished: self.finished,
            expected_key,
            poop_id: self.poop_id.clone(),
            segments: Vec::new(),
            active_anchor: None,
            hint_pinyin: None,
        }
    }

    fn tricky_view(&self) -> TypingView {
        let accuracy = if self.total == 0 {
            1.0
        } else {
            self.correct as f64 / self.total as f64
        };
        let done_len: usize = self
            .segments
            .iter()
            .enumerate()
            .map(|(i, s)| match s {
                Segment::Pinyin { py, .. } if i < self.active_seg => py.chars().count(),
                Segment::Pinyin { .. } if i == self.active_seg => {
                    self.active_typed.chars().count()
                }
                _ => 0,
            })
            .sum();
        let total_py = pinyin_total_len(&self.segments).max(1);
        let progress = (done_len as f64 / total_py as f64).min(1.0);

        let mut expected_key = None;
        let mut hint_pinyin = None;
        let mut segment_views = Vec::new();

        for (i, seg) in self.segments.iter().enumerate() {
            match seg {
                Segment::Literal { text } => {
                    segment_views.push(SegmentView {
                        kind: "literal".into(),
                        text: text.clone(),
                        han: None,
                        py: None,
                        typed: String::new(),
                        status: "readonly".into(),
                        active: false,
                    });
                }
                Segment::Pinyin { han, py } => {
                    let (typed, status, active) = if i < self.active_seg {
                        (py.clone(), "done".into(), false)
                    } else if i == self.active_seg {
                        let t = self.active_typed.clone();
                        let status = if self.finished {
                            "done".into()
                        } else {
                            "active".into()
                        };
                        if !self.finished {
                            hint_pinyin = Some(py.clone());
                            expected_key = py.chars().nth(t.chars().count()).map(|c| c.to_string());
                        }
                        (t, status, !self.finished)
                    } else {
                        (String::new(), "pending".into(), false)
                    };
                    segment_views.push(SegmentView {
                        kind: "pinyin".into(),
                        text: han.clone(),
                        han: Some(han.clone()),
                        py: Some(py.clone()),
                        typed,
                        status,
                        active,
                    });
                }
            }
        }

        TypingView {
            mode: self.mode,
            target: self.target.clone(),
            typed: self.active_typed.clone(),
            caret: self.active_typed.chars().count(),
            correct: self.correct,
            total: self.total,
            accuracy,
            progress,
            finished: self.finished,
            expected_key,
            poop_id: self.poop_id.clone(),
            segments: segment_views,
            active_anchor: Some(self.active_seg),
            hint_pinyin,
        }
    }

    pub fn handle_key(&mut self, key: &str) -> TypingView {
        if self.finished {
            return self.view();
        }
        if self.mode == PracticeMode::Tricky {
            self.handle_tricky_key(key);
        } else {
            self.handle_plain_key(key);
        }
        self.view()
    }

    fn handle_plain_key(&mut self, key: &str) {
        if key == "Backspace" {
            if let Some(ch) = self.typed.pop() {
                if self.total > 0 {
                    self.total -= 1;
                }
                let idx = self.typed.chars().count();
                if let Some(expected) = self.target.chars().nth(idx) {
                    if ch == expected && self.correct > 0 {
                        self.correct -= 1;
                    }
                }
            }
            return;
        }

        let input = normalize_key(key);
        if input == '\0' {
            return;
        }
        let idx = self.typed.chars().count();
        if idx >= self.target.chars().count() {
            return;
        }
        let expected = self.target.chars().nth(idx).unwrap();
        self.total += 1;
        if input == expected {
            self.correct += 1;
        }
        self.typed.push(input);
        if self.typed.chars().count() >= self.target.chars().count() {
            self.finished = true;
        }
    }

    fn handle_tricky_key(&mut self, key: &str) {
        let Some(Segment::Pinyin { py, .. }) = self.segments.get(self.active_seg).cloned() else {
            self.finished = true;
            return;
        };

        if key == "Backspace" {
            if let Some(ch) = self.active_typed.pop() {
                if self.total > 0 {
                    self.total -= 1;
                }
                let idx = self.active_typed.chars().count();
                if let Some(expected) = py.chars().nth(idx) {
                    if ch == expected && self.correct > 0 {
                        self.correct -= 1;
                    }
                }
            }
            return;
        }

        let input = normalize_key(key);
        if input == '\0' || input == ' ' {
            return;
        }
        // pinyin practice: lowercase letters only
        let input = input.to_ascii_lowercase();
        if !input.is_ascii_alphabetic() {
            return;
        }

        let idx = self.active_typed.chars().count();
        if idx >= py.chars().count() {
            return;
        }
        let expected = py.chars().nth(idx).unwrap();
        self.total += 1;
        if input == expected {
            self.correct += 1;
        }
        self.active_typed.push(input);

        if self.active_typed.chars().count() >= py.chars().count() {
            // move to next pinyin anchor
            if let Some(next) = next_pinyin_index(&self.segments, self.active_seg) {
                self.active_seg = next;
                self.active_typed.clear();
            } else {
                self.finished = true;
            }
        }
    }
}

fn normalize_key(key: &str) -> char {
    if key == " " || key == "Space" {
        return ' ';
    }
    let mut chars = key.chars();
    let c = chars.next().unwrap_or('\0');
    if chars.next().is_some() {
        return '\0';
    }
    c
}

fn pick<'a>(list: &'a [&'a str]) -> &'a str {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    list[rng.gen_range(0..list.len())]
}

fn pick_tricky() -> &'static TrickyTemplate {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    &TRICKY_TEMPLATES[rng.gen_range(0..TRICKY_TEMPLATES.len())]
}
