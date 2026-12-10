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
    Pinyin { han: String, py: String, focus: bool },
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
    pub focus: bool,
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
    /// 普通词：可打但不显示拼音
    Py(&'static str, &'static str),
    /// 易错词：显示拼音 + 加黑
    Focus(&'static str, &'static str),
}

const TRICKY_TEMPLATES: &[TrickyTemplate] = &[
    // 每个汉字词都要敲拼音；标点为 Literal（跳过）
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("我", "wo"),
            TrickyPart::Py("要", "yao"),
            TrickyPart::Focus("下载", "xiazai"),
            TrickyPart::Py("这个", "zhege"),
            TrickyPart::Focus("文件", "wenjian"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("再", "zai"),
            TrickyPart::Focus("安装", "anzhuang"),
            TrickyPart::Py("一次", "yici"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("请", "qing"),
            TrickyPart::Py("先", "xian"),
            TrickyPart::Focus("登录", "denglu"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("输入", "shuru"),
            TrickyPart::Focus("密码", "mima"),
            TrickyPart::Py("和", "he"),
            TrickyPart::Focus("名字", "mingzi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("他", "ta"),
            TrickyPart::Focus("已经", "yijing"),
            TrickyPart::Py("在", "zai"),
            TrickyPart::Focus("北京", "beijing"),
            TrickyPart::Lit("，"),
            TrickyPart::Focus("因为", "yinwei"),
            TrickyPart::Focus("工作", "gongzuo"),
            TrickyPart::Py("太", "tai"),
            TrickyPart::Py("忙", "mang"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("这次", "zheci"),
            TrickyPart::Focus("成功", "chenggong"),
            TrickyPart::Py("了", "le"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("下次", "xiaci"),
            TrickyPart::Py("还要", "haiyao"),
            TrickyPart::Focus("继续", "jixu"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("不要", "buyao"),
            TrickyPart::Focus("放弃", "fangqi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("打开", "dakai"),
            TrickyPart::Focus("电脑", "diannao"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("检查", "jiancha"),
            TrickyPart::Focus("网络", "wangluo"),
            TrickyPart::Py("和", "he"),
            TrickyPart::Focus("邮箱", "youxiang"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("把", "ba"),
            TrickyPart::Focus("照片", "zhaopian"),
            TrickyPart::Py("发到", "fadao"),
            TrickyPart::Focus("微信", "weixin"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("再", "zai"),
            TrickyPart::Focus("分享", "fenxiang"),
            TrickyPart::Py("给", "gei"),
            TrickyPart::Py("同学", "tongxue"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("记得", "jide"),
            TrickyPart::Focus("明天", "mingtian"),
            TrickyPart::Py("带上", "daishang"),
            TrickyPart::Focus("钥匙", "yaoshi"),
            TrickyPart::Py("和", "he"),
            TrickyPart::Focus("手机", "shouji"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("这个", "zhege"),
            TrickyPart::Focus("问题", "wenti"),
            TrickyPart::Py("很", "hen"),
            TrickyPart::Focus("简单", "jiandan"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("只要", "zhiyao"),
            TrickyPart::Focus("认真", "renzhen"),
            TrickyPart::Py("就行", "jiuxing"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("先", "xian"),
            TrickyPart::Focus("保存", "baocun"),
            TrickyPart::Py("草稿", "caogao"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("再", "zai"),
            TrickyPart::Focus("发送", "fasong"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("最后", "zuihou"),
            TrickyPart::Focus("关闭", "guanbi"),
            TrickyPart::Py("窗口", "chuangkou"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("她的", "tade"),
            TrickyPart::Focus("声音", "shengyin"),
            TrickyPart::Py("很", "hen"),
            TrickyPart::Focus("清楚", "qingchu"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("说的是", "shuodeshi"),
            TrickyPart::Focus("重要", "zhongyao"),
            TrickyPart::Py("通知", "tongzhi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("周末", "zhoumo"),
            TrickyPart::Py("去", "qu"),
            TrickyPart::Focus("超市", "chaoshi"),
            TrickyPart::Py("买", "mai"),
            TrickyPart::Focus("水果", "shuiguo"),
            TrickyPart::Py("和", "he"),
            TrickyPart::Focus("牛奶", "niunai"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("请", "qing"),
            TrickyPart::Focus("确认", "queren"),
            TrickyPart::Py("订单", "dingdan"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("填写", "tianxie"),
            TrickyPart::Focus("地址", "dizhi"),
            TrickyPart::Py("与", "yu"),
            TrickyPart::Focus("电话", "dianhua"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("学习", "xuexi"),
            TrickyPart::Focus("拼音", "pinyin"),
            TrickyPart::Py("时", "shi"),
            TrickyPart::Lit("，"),
            TrickyPart::Focus("经常", "jingchang"),
            TrickyPart::Py("会", "hui"),
            TrickyPart::Py("把", "ba"),
            TrickyPart::Focus("顺序", "shunxu"),
            TrickyPart::Py("打乱", "daluan"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("把", "ba"),
            TrickyPart::Focus("音乐", "yinyue"),
            TrickyPart::Py("调小", "tiaoxiao"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("专心", "zhuanxin"),
            TrickyPart::Focus("工作", "gongzuo"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("提高", "tigao"),
            TrickyPart::Focus("效率", "xiaolv"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("今天", "jintian"),
            TrickyPart::Focus("天气", "tianqi"),
            TrickyPart::Py("不错", "bucuo"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("适合", "shihe"),
            TrickyPart::Focus("运动", "yundong"),
            TrickyPart::Py("和", "he"),
            TrickyPart::Focus("散步", "sanbu"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("先", "xian"),
            TrickyPart::Focus("连接", "lianjie"),
            TrickyPart::Py("热点", "redian"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("再", "zai"),
            TrickyPart::Py("打开", "dakai"),
            TrickyPart::Focus("浏览器", "liulanqi"),
            TrickyPart::Py("去", "qu"),
            TrickyPart::Focus("搜索", "sousuo"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("这份", "zhefen"),
            TrickyPart::Focus("报告", "baogao"),
            TrickyPart::Py("需要", "xuyao"),
            TrickyPart::Focus("修改", "xiugai"),
            TrickyPart::Py("后", "hou"),
            TrickyPart::Py("才能", "caineng"),
            TrickyPart::Focus("提交", "tijiao"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("小朋友", "xiaopengyou"),
            TrickyPart::Py("在", "zai"),
            TrickyPart::Focus("学校", "xuexiao"),
            TrickyPart::Py("学习", "xuexi"),
            TrickyPart::Focus("汉语", "hanyu"),
            TrickyPart::Py("和", "he"),
            TrickyPart::Focus("英语", "yingyu"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("出门", "chumen"),
            TrickyPart::Py("前", "qian"),
            TrickyPart::Py("检查", "jiancha"),
            TrickyPart::Focus("窗户", "chuanghu"),
            TrickyPart::Lit("、"),
            TrickyPart::Focus("电源", "dianyuan"),
            TrickyPart::Py("和", "he"),
            TrickyPart::Focus("煤气", "meiqi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("把", "ba"),
            TrickyPart::Focus("数据", "shuju"),
            TrickyPart::Py("备份", "beifen"),
            TrickyPart::Py("到", "dao"),
            TrickyPart::Focus("云端", "yunduan"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("防止", "fangzhi"),
            TrickyPart::Focus("丢失", "diushi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("会议", "huiyi"),
            TrickyPart::Py("改到", "gaidao"),
            TrickyPart::Focus("下午", "xiawu"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("请", "qing"),
            TrickyPart::Py("准时", "zhunshi"),
            TrickyPart::Focus("参加", "canjia"),
            TrickyPart::Py("并", "bing"),
            TrickyPart::Py("做好", "zuohao"),
            TrickyPart::Focus("准备", "zhunbei"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("这道", "zhedao"),
            TrickyPart::Focus("题目", "timu"),
            TrickyPart::Py("有点", "youdian"),
            TrickyPart::Focus("困难", "kunnan"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("需要", "xuyao"),
            TrickyPart::Focus("耐心", "naixin"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("请", "qing"),
            TrickyPart::Py("把", "ba"),
            TrickyPart::Focus("声音", "shengyin"),
            TrickyPart::Py("调大", "tiaoda"),
            TrickyPart::Py("一点", "yidian"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("我", "wo"),
            TrickyPart::Py("听", "ting"),
            TrickyPart::Py("不太", "butai"),
            TrickyPart::Focus("清楚", "qingchu"),
            TrickyPart::Py("你的", "nide"),
            TrickyPart::Focus("名字", "mingzi"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("完成", "wancheng"),
            TrickyPart::Focus("注册", "zhuce"),
            TrickyPart::Py("后", "hou"),
            TrickyPart::Py("即可", "jike"),
            TrickyPart::Focus("登录", "denglu"),
            TrickyPart::Py("并", "bing"),
            TrickyPart::Focus("下载", "xiazai"),
            TrickyPart::Py("资料", "ziliao"),
            TrickyPart::Lit("。"),
        ],
    },
    TrickyTemplate {
        parts: &[
            TrickyPart::Py("他", "ta"),
            TrickyPart::Py("把", "ba"),
            TrickyPart::Focus("钥匙", "yaoshi"),
            TrickyPart::Py("忘在", "wangzai"),
            TrickyPart::Focus("家里", "jiali"),
            TrickyPart::Lit("，"),
            TrickyPart::Py("只好", "zhihao"),
            TrickyPart::Focus("等待", "dengdai"),
            TrickyPart::Py("家人", "jiaren"),
            TrickyPart::Lit("。"),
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
                    focus: false,
                });
            }
            TrickyPart::Focus(han, py) => {
                display.push_str(han);
                segs.push(Segment::Pinyin {
                    han: (*han).to_string(),
                    py: (*py).to_string(),
                    focus: true,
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
                        focus: false,
                    });
                }
                Segment::Pinyin { han, py, focus } => {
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
                            // 仅易错词展示拼音提示
                            if *focus {
                                hint_pinyin = Some(py.clone());
                            }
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
                        focus: *focus,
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
