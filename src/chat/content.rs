use rand::prelude::IndexedRandom;

pub static GREETINGS: &[&str] = &[
    "Hello!",
    "Hey there!",
    "Hi!",
    "Yo!",
    "Howdy!",
    "Buzz buzz!",
    "What's up?",
    "Greetings!",
];

pub static PRAISE_KEYWORDS: &[&str] = &[
    "good bot", "nice", "great", "awesome", "thanks", "thank you", "love you", "well done", "gg", "bravo",
];

pub static PRAISE_RESPONSES: &[&str] = &[
    "Aw, thanks! I'm buzzing with joy!",
    "Thanks! Doing my best to be a good bot.",
    "You're too kind!",
    "Appreciated!",
    "Buzz-tastic! Thank you!",
];

pub static REPRIMAND_KEYWORDS: &[&str] = &[
    "bad bot", "stupid", "dumb", "hate", "sucks", "terrible", "awful", "wrong", "useless",
];

pub static REPRIMAND_RESPONSES: &[&str] = &[
    "I'm sorry! I'll try to do better next time.",
    "Ouch, that stung. I'll improve!",
    "My bad! I'll work on it.",
    "Thanks for the feedback—I'll get better.",
];

pub fn random_from<'a>(list: &'a [&'a str]) -> &'a str {
    let mut rng = rand::rng();
    list.choose(&mut rng).copied().unwrap_or("")
}
