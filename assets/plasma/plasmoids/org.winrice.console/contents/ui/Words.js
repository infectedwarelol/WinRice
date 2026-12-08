.pragma library

const words = [
    { hanzi: "新", pinyin: "xīn", english: "new" },
    { hanzi: "安", pinyin: "ān", english: "peace" },
    { hanzi: "慢", pinyin: "màn", english: "slow" },
    { hanzi: "光", pinyin: "guāng", english: "light" },
    { hanzi: "水", pinyin: "shuǐ", english: "water" },
    { hanzi: "海", pinyin: "hǎi", english: "sea" },
    { hanzi: "梦", pinyin: "mèng", english: "dream" },
    { hanzi: "云", pinyin: "yún", english: "cloud" },
    { hanzi: "星", pinyin: "xīng", english: "star" },
    { hanzi: "风", pinyin: "fēng", english: "wind" },
    { hanzi: "电", pinyin: "diàn", english: "electric" },
    { hanzi: "网", pinyin: "wǎng", english: "net" },
    { hanzi: "未来", pinyin: "wèilái", english: "future" },
    { hanzi: "玻璃", pinyin: "bōli", english: "glass" },
    { hanzi: "泡泡", pinyin: "pàopao", english: "bubble" },
    { hanzi: "音乐", pinyin: "yīnyuè", english: "music" },
    { hanzi: "朋友", pinyin: "péngyou", english: "friend" },
    { hanzi: "快乐", pinyin: "kuàilè", english: "happy" },
    { hanzi: "天空", pinyin: "tiānkōng", english: "sky" },
    { hanzi: "城市", pinyin: "chéngshì", english: "city" },
    { hanzi: "信号", pinyin: "xìnhào", english: "signal" },
    { hanzi: "屏幕", pinyin: "píngmù", english: "screen" },
    { hanzi: "游戏", pinyin: "yóuxì", english: "game" },
    { hanzi: "晴", pinyin: "qíng", english: "clear sky" },
    { hanzi: "静", pinyin: "jìng", english: "calm" },
    { hanzi: "蓝", pinyin: "lán", english: "blue" },
    { hanzi: "家", pinyin: "jiā", english: "home" },
    { hanzi: "路", pinyin: "lù", english: "road" }
];

function dayIndex(date) {
    const start = new Date(date.getFullYear(), 0, 0);
    const dayOfYear = Math.floor((date - start) / 86400000);
    return dayOfYear % words.length;
}

function wordAt(index) {
    const wrapped = ((index % words.length) + words.length) % words.length;
    return words[wrapped];
}
