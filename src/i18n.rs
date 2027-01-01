use crate::config::Language;

/// Native UI & astrology label localization for English, Hindi (Devanagari), and Bengali (Bangla).
pub fn tr(lang: Language, en: &'static str, hi: &'static str, bn: &'static str) -> &'static str {
    match lang {
        Language::English => en,
        Language::Hindi => hi,
        Language::Bengali => bn,
    }
}

pub fn planet_name(idx: usize, lang: Language) -> &'static str {
    const EN: [&str; 9] = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu"];
    const HI: [&str; 9] = ["सूर्य", "चन्द्र", "मंगल", "बुध", "गुरु", "शुक्र", "शनि", "राहु", "केतु"];
    const BN: [&str; 9] = ["সূর্য", "চন্দ্র", "মঙ্গল", "বুধ", "বৃহস্পতি", "শুক্র", "শনি", "রাহু", "কেতু"];
    let i = idx % 9;
    match lang {
        Language::English => EN[i],
        Language::Hindi => HI[i],
        Language::Bengali => BN[i],
    }
}

pub fn planet_short(idx: usize, lang: Language) -> &'static str {
    const EN: [&str; 9] = ["Su", "Mo", "Ma", "Me", "Ju", "Ve", "Sa", "Ra", "Ke"];
    const HI: [&str; 9] = ["सू", "चं", "मं", "बु", "गु", "शु", "श", "रा", "के"];
    const BN: [&str; 9] = ["সূ", "চ", "ম", "বু", "বৃ", "শু", "শ", "রা", "কে"];
    let i = idx % 9;
    match lang {
        Language::English => EN[i],
        Language::Hindi => HI[i],
        Language::Bengali => BN[i],
    }
}

pub fn sign_name(sign: usize, lang: Language) -> &'static str {
    const EN: [&str; 12] = [
        "Aries", "Taurus", "Gemini", "Cancer", "Leo", "Virgo",
        "Libra", "Scorpio", "Sagittarius", "Capricorn", "Aquarius", "Pisces",
    ];
    const HI: [&str; 12] = [
        "मेष", "वृषभ", "मिथुन", "कर्क", "सिंह", "कन्या",
        "तुला", "वृश्चिक", "धनु", "मकर", "कुम्भ", "मीन",
    ];
    const BN: [&str; 12] = [
        "মেষ", "বৃষ", "মিথুন", "কর্কট", "সিংহ", "কন্যা",
        "তুলা", "বৃশ্চিক", "ধনু", "মকর", "কুম্ভ", "মীন",
    ];
    let i = sign % 12;
    match lang {
        Language::English => EN[i],
        Language::Hindi => HI[i],
        Language::Bengali => BN[i],
    }
}

pub fn sign_short(sign: usize, lang: Language) -> &'static str {
    const EN: [&str; 12] = ["Ari", "Tau", "Gem", "Can", "Leo", "Vir", "Lib", "Sco", "Sag", "Cap", "Aqu", "Pis"];
    match lang {
        Language::English => EN[sign % 12],
        Language::Hindi | Language::Bengali => sign_name(sign, lang),
    }
}

pub fn nakshatra_name(idx: usize, lang: Language) -> &'static str {
    const EN: [&str; 27] = [
        "Ashwini", "Bharani", "Krittika", "Rohini", "Mrigashira", "Ardra",
        "Punarvasu", "Pushya", "Ashlesha", "Magha", "Purva Phalguni", "Uttara Phalguni",
        "Hasta", "Chitra", "Swati", "Vishakha", "Anuradha", "Jyeshtha",
        "Mula", "Purva Ashadha", "Uttara Ashadha", "Shravana", "Dhanishta", "Shatabhisha",
        "Purva Bhadrapada", "Uttara Bhadrapada", "Revati",
    ];
    const HI: [&str; 27] = [
        "अश्विनी", "भरणी", "कृत्तिका", "रोहिणी", "मृगशिरा", "आर्द्रा",
        "पुनर्वसु", "पुष्य", "अश्लेषा", "मघा", "पूर्वाफाल्गुनी", "उत्तराफाल्गुनी",
        "हस्त", "चित्रा", "स्वाति", "विशाखा", "अनुराधा", "ज्येष्ठा",
        "मूल", "पूर्वाषाढ़ा", "उत्तराषाढ़ा", "श्रवण", "धनिष्ठा", "शतभिषा",
        "पूर्वाभाद्रपद", "उत्तराभाद्रपद", "रेवती",
    ];
    const BN: [&str; 27] = [
        "অশ্বিনী", "ভরণী", "কৃত্তিকা", "রোহিণী", "মৃগশিরা", "আর্দ্রা",
        "পুনর্বসু", "পুষ্যা", "অশ্লেষা", "মঘা", "পূর্বফল্গুনী", "উত্তরফল্গুনী",
        "হস্তা", "চিত্রা", "স্বাতী", "বিশাখা", "অনুরাধা", "জ্যেষ্ঠা",
        "মূলা", "পূর্বাষাঢ়া", "উত্তরাষাঢ়া", "শ্রবণা", "ধনিষ্ঠা", "শতভিষা",
        "পূর্বভাদ্রপদ", "উত্তরভাদ্রপদ", "রেবতী",
    ];
    let i = idx % 27;
    match lang {
        Language::English => EN[i],
        Language::Hindi => HI[i],
        Language::Bengali => BN[i],
    }
}

pub fn dignity_label(d: &'static str, lang: Language) -> &'static str {
    match (d, lang) {
        ("Exalted", Language::Hindi) => "उच्च",
        ("Debilitated", Language::Hindi) => "नीच",
        ("Own Sign", Language::Hindi) => "स्वराशि",
        ("Friend", Language::Hindi) => "मित्र",
        ("Enemy", Language::Hindi) => "शत्रु",
        ("Neutral", Language::Hindi) => "सम",
        ("Exalted", Language::Bengali) => "তুঙ্গী",
        ("Debilitated", Language::Bengali) => "নীচস্থ",
        ("Own Sign", Language::Bengali) => "স্বক্ষেত্র",
        ("Friend", Language::Bengali) => "মিত্র",
        ("Enemy", Language::Bengali) => "শত্রু",
        ("Neutral", Language::Bengali) => "সম",
        _ => d,
    }
}

pub fn asc_short(lang: Language) -> &'static str {
    tr(lang, "Asc", "लग्न", "লগ্ন")
}

pub fn tithi_label(name: &'static str, lang: Language) -> &'static str {
    match (name, lang) {
        ("Pratipada", Language::Hindi) => "प्रतिपदा",
        ("Dwitiya", Language::Hindi) => "द्वितीया",
        ("Tritiya", Language::Hindi) => "तृतीया",
        ("Chaturthi", Language::Hindi) => "चतुर्थी",
        ("Panchami", Language::Hindi) => "पंचमी",
        ("Shashthi", Language::Hindi) => "षष्ठी",
        ("Saptami", Language::Hindi) => "सप्तमी",
        ("Ashtami", Language::Hindi) => "अष्टमी",
        ("Navami", Language::Hindi) => "नवमी",
        ("Dashami", Language::Hindi) => "दशमी",
        ("Ekadashi", Language::Hindi) => "एकादशी",
        ("Dwadashi", Language::Hindi) => "द्वादशी",
        ("Trayodashi", Language::Hindi) => "त्रयोदशी",
        ("Chaturdashi", Language::Hindi) => "चतुर्दशी",
        ("Purnima", Language::Hindi) => "पूर्णिमा",
        ("Amavasya", Language::Hindi) => "अमावस्या",
        ("Pratipada", Language::Bengali) => "প্রতিপদ",
        ("Dwitiya", Language::Bengali) => "দ্বিতীয়া",
        ("Tritiya", Language::Bengali) => "তৃতীয়া",
        ("Chaturthi", Language::Bengali) => "চতুর্থী",
        ("Panchami", Language::Bengali) => "পঞ্চমী",
        ("Shashthi", Language::Bengali) => "ষষ্ঠী",
        ("Saptami", Language::Bengali) => "সপ্তমী",
        ("Ashtami", Language::Bengali) => "অষ্টমী",
        ("Navami", Language::Bengali) => "নবমী",
        ("Dashami", Language::Bengali) => "দশমী",
        ("Ekadashi", Language::Bengali) => "একাদশী",
        ("Dwadashi", Language::Bengali) => "দ্বাদশী",
        ("Trayodashi", Language::Bengali) => "ত্রয়োদশী",
        ("Chaturdashi", Language::Bengali) => "চতুর্দশী",
        ("Purnima", Language::Bengali) => "পূর্ণিমা",
        ("Amavasya", Language::Bengali) => "অমাবস্যা",
        _ => name,
    }
}

pub fn vara_label(name: &'static str, lang: Language) -> &'static str {
    match (name, lang) {
        ("Monday", Language::Hindi) => "सोमवार",
        ("Tuesday", Language::Hindi) => "मंगलवार",
        ("Wednesday", Language::Hindi) => "बुधवार",
        ("Thursday", Language::Hindi) => "गुरुवार",
        ("Friday", Language::Hindi) => "शुक्रवार",
        ("Saturday", Language::Hindi) => "शनिवार",
        ("Sunday", Language::Hindi) => "रविवार",
        ("Monday", Language::Bengali) => "সোমবার",
        ("Tuesday", Language::Bengali) => "মঙ্গলবার",
        ("Wednesday", Language::Bengali) => "বুধবার",
        ("Thursday", Language::Bengali) => "বৃহস্পতিবার",
        ("Friday", Language::Bengali) => "শুক্রবার",
        ("Saturday", Language::Bengali) => "শনিবার",
        ("Sunday", Language::Bengali) => "রবিবার",
        _ => name,
    }
}

pub fn paksha_label(name: &'static str, lang: Language) -> &'static str {
    match (name, lang) {
        ("Shukla", Language::Hindi) => "शुक्ल",
        ("Krishna", Language::Hindi) => "कृष्ण",
        ("Shukla", Language::Bengali) => "শুক্ল",
        ("Krishna", Language::Bengali) => "কৃষ্ণ",
        _ => name,
    }
}

pub fn effect_label(name: &'static str, lang: Language) -> &'static str {
    match (name, lang) {
        ("Favorable", Language::Hindi) => "शुभ",
        ("Neutral", Language::Hindi) => "मध्यम",
        ("Challenging", Language::Hindi) => "प्रतिकूल",
        ("Favorable", Language::Bengali) => "শুভ",
        ("Neutral", Language::Bengali) => "মধ্যম",
        ("Challenging", Language::Bengali) => "প্রতিকূল",
        _ => name,
    }
}

pub fn general_prediction_for_lagna(lagna_sign: usize, lang: Language) -> &'static str {
    match lang {
        Language::English => match lagna_sign % 12 {
            0 => "Aries Lagna: Energetic, pioneering, courageous, and direct. Strong initiative and leadership drive; cultivate patience and measured judgment.",
            1 => "Taurus Lagna: Grounded, artistic, patient, and security-oriented. Values stability, comfort, and steady material growth.",
            2 => "Gemini Lagna: Intellectual, communicative, adaptable, and curious. Excels in learning, writing, trade, and multi-tasking.",
            3 => "Cancer Lagna: Empathetic, intuitive, protective, and family-centered. Deep emotional intelligence paired with creative imagination.",
            4 => "Leo Lagna: Confident, generous, dignified, and commanding. Natural organizer with strong self-expression and sense of honor.",
            5 => "Virgo Lagna: Analytical, methodical, conscientious, and service-minded. Sharp eye for detail, systems, healing, and precision.",
            6 => "Libra Lagna: Diplomatic, balanced, aesthetic, and partnership-oriented. Seeks harmony, fairness, beauty, and social grace.",
            7 => "Scorpio Lagna: Intense, determined, perceptive, and transformative. Deep research ability, emotional resilience, and inner strength.",
            8 => "Sagittarius Lagna: Optimistic, philosophical, principled, and expansive. Drawn to higher knowledge, ethics, teaching, and travel.",
            9 => "Capricorn Lagna: Disciplined, ambitious, pragmatic, and persevering. Builds lasting achievement through steady responsibility.",
            10 => "Aquarius Lagna: Innovative, independent, humanitarian, and visionary. Thinks ahead of the curve with strong social ideals.",
            _ => "Pisces Lagna: Compassionate, imaginative, spiritual, and intuitive. Deep empathy, artistic sensitivity, and philosophical depth.",
        },
        Language::Hindi => match lagna_sign % 12 {
            0 => "मेष लग्न: ऊर्जावान, साहसी, नेतृत्व क्षमता से युक्त तथा स्पष्टवादी। कार्य आरंभ करने की प्रबल शक्ति रहती है; धैर्य एवं संतुलन लाभदायक होता है।",
            1 => "वृषभ लग्न: स्थिर, कलाप्रेमी, धैर्यशील एवं व्यावहारिक। भौतिक सुख, सुरक्षा तथा निरंतर प्रगति को प्राथमिकता देते हैं।",
            2 => "मिथुन लग्न: बुद्धिमान, वाकपटु, जिज्ञासु एवं बहुमुखी प्रतिभा सम्पन्न। अध्ययन, लेखन, व्यापार और संवाद में विशेष सफलता मिलती है।",
            3 => "कर्क लग्न: संवेदनशील, भावुक, अंतर्ज्ञानी एवं परिवारप्रिय। रचनात्मक कल्पनाशक्ति और दूसरों की देखभाल का गुण प्रबल रहता है।",
            4 => "सिंह लग्न: आत्मविश्वासी, उदार, प्रभावशाली एवं स्वाभिमानी। स्वाभाविक नेतृत्व क्षमता और स्पष्ट अभिव्यक्ति होती है।",
            5 => "कन्या लग्न: विश्लेषणात्मक, सुव्यवस्थित, कर्तव्यनिष्ठ एवं सूक्ष्मदर्शी। विज्ञान, लेखांकन, चिकित्सा एवं योजना निर्माण में निपुण।",
            6 => "तुला लग्न: कूटनीतिक, न्यायप्रिय, सौंदर्यप्रेमी एवं सहयोगी। जीवन में संतुलन, सामंजस्य और मधुर संबंधों को महत्व देते हैं।",
            7 => "वृश्चिक लग्न: दृढ़ निश्चयी, गम्भीर, शोधपरक एवं प्रभावशाली। कठिन परिस्थितियों से उबरने की अद्भुत मानसिक शक्ति होती है।",
            8 => "धनु लग्न: आशावादी, दार्शनिक, धर्मपरायण एवं ज्ञानपिपासु। उच्च शिक्षा, मार्गदर्शन, न्याय और यात्राओं में रुचि रहती है।",
            9 => "मकर लग्न: अनुशासित, महत्वाकांक्षी, व्यावहारिक एवं परिश्रमी। धैर्य और उत्तरदायित्व से दीर्घकालिक सफलता अर्जित करते हैं।",
            10 => "कुम्भ लग्न: नवाचारी, स्वतंत्र विचारों वाले, परोपकारी एवं दूरदर्शी। समाज सुधार और नवीन विचारों की ओर झुकाव रहता है।",
            _ => "मीन लग्न: दयालु, कल्पनाशील, आध्यात्मिक एवं सहृदय। कला, साधना, शिक्षण और अंतर्ज्ञान में विशेष क्षमता होती है।",
        },
        Language::Bengali => match lagna_sign % 12 {
            0 => "মেষ লগ্ন: উদ্যমী, সাহসী, নেতৃত্বগুণসম্পন্ন ও স্পষ্টবাদী। নতুন কাজে দ্রুত অগ্রসর হন; ধৈর্য ও বিবেচনা সাফল্য বাড়ায়।",
            1 => "বৃষ লগ্ন: স্থির, শিল্পপ্রেমী, ধৈর্যশীল ও বাস্তববাদী। আর্থিক নিরাপত্তা, সৌন্দর্য ও ধারাবাহিক উন্নতিতে মনোযোগী।",
            2 => "মিথুন লগ্ন: বুদ্ধিমান, বাকপটু, কৌতূহলী ও বহুমুখী প্রতিভার অধিকারী। শিক্ষা, লেখালেখি, ব্যবসা ও যোগাযোগে পারদর্শী।",
            3 => "কর্কট লগ্ন: সংবেদনশীল, কল্পনাপ্রবণ, আন্তরিক ও পরিবারকেন্দ্রিক। গভীর অনুভূতি ও অন্যের যত্ন নেওয়ার প্রবণতা প্রবল।",
            4 => "সিংহ লগ্ন: আত্মবিশ্বাসী, উদার, প্রভাবশালী ও মর্যাদাশীল। স্বাভাবিক নেতৃত্বগুণ ও দৃঢ় আত্মপ্রকাশ ক্ষমতা থাকে।",
            5 => "কন্যা লগ্ন: বিশ্লেষণধর্মী, সুশৃঙ্খল, কর্তব্যনিষ্ঠ ও সূক্ষ্মদর্শী। পরিকল্পনা, হিসাব, চিকিৎসা ও গবেষণায় দক্ষতা থাকে।",
            6 => "তুলা লগ্ন: কূটনৈতিক, ন্যায়পরায়ণ, সৌন্দর্যপ্রিয় ও সহযোগিতামূলক। জীবনে ভারসাম্য, শান্তি ও সুসম্পর্ক বজায় রাখতে আগ্রহী।",
            7 => "বৃশ্চিক লগ্ন: দৃঢ়প্রতিজ্ঞ, গভীরচেতা, অনুসন্ধিৎসু ও সহনশীল। কঠিন পরিস্থিতি অতিক্রমের অসাধারণ মানসিক শক্তি থাকে।",
            8 => "ধনু লগ্ন: আশাবাদী, দার্শনিক, নীতিবান ও জ্ঞানপিপাসু। উচ্চশিক্ষা, অধ্যাপনা, ধর্ম ও ভ্রমণের প্রতি আকর্ষণ বেশি।",
            9 => "মকর লগ্ন: শৃঙ্খলাপন্থী, উচ্চাকাঙ্ক্ষী, বাস্তববুদ্ধিসম্পন্ন ও পরিশ্রমী। দায়িত্বশীলতা ও অধ্যবসায়ে স্থায়ী সাফল্য লাভ করেন।",
            10 => "কুম্ভ লগ্ন: উদ্ভাবনী, স্বাধীনচেতা, মানবিক ও দূরদর্শী। সমাজকল্যাণ ও নতুন চিন্তার প্রতি বিশেষ ঝোঁক থাকে।",
            _ => "মীন লগ্ন: দয়ালু, কল্পনাপ্রবণ, আধ্যাত্মিক ও সহানুভূতিশীল। শিল্প, সাহিত্য, সাধনা ও অন্তর্জ্ঞানে বিশেষ ক্ষমতা থাকে।",
        },
    }
}
