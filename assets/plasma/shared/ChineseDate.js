.pragma library

const numerals = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九", "十"];
const numeralPinyin = ["líng", "yī", "èr", "sān", "sì", "wǔ", "liù", "qī", "bā", "jiǔ", "shí"];
const weekdayNumerals = ["日", "一", "二", "三", "四", "五", "六"];
const weekdayPinyin = ["rì", "yī", "èr", "sān", "sì", "wǔ", "liù"];
const weekdayEnglish = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const periods = [
    { until: 5, hanzi: "凌晨", pinyin: "língchén", english: "small hours" },
    { until: 8, hanzi: "早上", pinyin: "zǎoshang", english: "morning" },
    { until: 11, hanzi: "上午", pinyin: "shàngwǔ", english: "forenoon" },
    { until: 13, hanzi: "中午", pinyin: "zhōngwǔ", english: "noon" },
    { until: 18, hanzi: "下午", pinyin: "xiàwǔ", english: "afternoon" },
    { until: 24, hanzi: "晚上", pinyin: "wǎnshang", english: "evening" }
];

function numberHanzi(value) {
    if (value <= 10) {
        return numerals[value];
    }
    if (value < 20) {
        return "十" + numerals[value - 10];
    }
    const tens = Math.floor(value / 10);
    const ones = value % 10;
    return numerals[tens] + "十" + (ones > 0 ? numerals[ones] : "");
}

function numberPinyin(value) {
    if (value <= 10) {
        return numeralPinyin[value];
    }
    if (value < 20) {
        return "shí" + numeralPinyin[value - 10];
    }
    const tens = Math.floor(value / 10);
    const ones = value % 10;
    return numeralPinyin[tens] + "shí" + (ones > 0 ? numeralPinyin[ones] : "");
}

function weekdayHanzi(date) {
    return "星期" + weekdayNumerals[date.getDay()];
}

function weekdayPinyinOf(date) {
    return "xīngqī" + weekdayPinyin[date.getDay()];
}

function weekdayEnglishOf(date) {
    return weekdayEnglish[date.getDay()];
}

function dateHanzi(date) {
    return (date.getMonth() + 1) + "月" + date.getDate() + "日";
}

function datePinyin(date) {
    return numberPinyin(date.getMonth() + 1) + " yuè " + numberPinyin(date.getDate()) + " rì";
}

function periodOf(date) {
    const hour = date.getHours();
    for (let index = 0; index < periods.length; index++) {
        if (hour < periods[index].until) {
            return periods[index];
        }
    }
    return periods[periods.length - 1];
}

function twoDigits(value) {
    return value < 10 ? "0" + value : "" + value;
}
