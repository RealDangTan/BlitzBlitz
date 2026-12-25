# Product landscape: gamified tasks and habits, and achievement logging (checked 23 December 2026)

How to read the evidence tags:

- **[V]** I opened the page, source file, API record or review feed myself.
- **[S]** I only saw it in a search-result summary. Treat it as a lead, not a confirmed fact.
- **[CALC]** My own arithmetic from a formula I read at source.
- **RULE** = official rule or source code. **USER** = one person's anecdote. **STUDY** = research. **VENDOR** = the company's own claim about results.

Reddit blocks automated access, so no Reddit thread was read. User feedback comes from Hacker News comments and Apple's public US review feeds. The feeds were sorted by "most helpful" (100 to 150 reviews per app), which skews positive and old. Individual reviews show that a complaint exists, never how common it is.

---

## 1. Gamified productivity: what earns points, how levels scale, what happens on a miss, how people cheat

### Takeaway
Most products reward the tick, not the work, so points inflate and then stop meaning anything. The clearest good patterns are Loop's decaying strength score (a miss costs a few points, never everything), Strava's weekly streak with back-dating, Finch's no-harm pet, and Duolingo's finding that a tiny daily minimum beats a high one. The clearest bad patterns are Habitica's HP loss and any currency that runs out of things to buy.

### Cited Findings

**Todoist Karma**
- RULE [V]: Points come from adding tasks, completing on time, using advanced features (labels, recurring dates, reminders), reaching daily or weekly goals, and keeping streaks. The page gives **no point values**. — [Todoist help](https://www.todoist.com/help/articles/introduction-to-karma-OgWkWy)
- RULE [V]: Eight levels: Beginner 0, Novice 500, Intermediate 2,500, Professional 5,000, Expert 7,500, Master 10,000, Grand Master 20,000, Enlightened 50,000+. Points get harder to earn as the level rises. — [Todoist help](https://www.todoist.com/help/articles/introduction-to-karma-OgWkWy)
- RULE [V]: Points are lost when tasks are **five or more days overdue**. The amount is not published. — [Todoist help](https://www.todoist.com/help/articles/introduction-to-karma-OgWkWy)
- RULE [V]: Weekly days off can be set. A goal of 0 always counts as met. Karma can be switched off completely. Only support can reset it (back to 50), and support can restore only the most recent broken streak, for Pro and Business users. — [Todoist help](https://www.todoist.com/help/articles/introduction-to-karma-OgWkWy)
- RULE [S]: Default goals are 5 tasks a day and 25 a week. Vacation mode protects the streak, but the user must remember to turn it on and off. — [Todoist help](https://todoist.com/help/articles/introduction-to-karma)
- USER [V]: One reviewer returns daily for "karma and streaks" (107 weeks), but forgot vacation mode before that and "cried when I came back". — [App Store feed, 2024-03-01](https://itunes.apple.com/us/rss/customerreviews/page=1/id=572688855/sortby=mosthelpful/json)
- USER [V]: Another wanted a "not done" state. The only choices were a false tick, a reschedule or a delete, so he ticked a workout he had skipped. — [App Store feed, 2018-01-12](https://itunes.apple.com/us/rss/customerreviews/page=1/id=572688855/sortby=mosthelpful/json)
- USER [V]: One commenter calls it "too much on the human side" but easy to ignore. — [HN, 2022](https://news.ycombinator.com/item?id=32032352)

**TickTick**
- RULE [V]: Points come from adding or completing tasks, with a bonus for on-time completion. Tasks left unprocessed or expired can lose points. There are **12 levels**. The score updates once a day at 00:00. Point values are not published. — [TickTick help](https://help.ticktick.com/articles/7082302534169133056)
- RULE [V]: Completion rate = tasks completed ÷ tasks scheduled for that period, shown for today, week and month. — [TickTick help](https://help.ticktick.com/articles/7082302534169133056)
- RULE [V]: Six badge types: days used, Premium months, tasks completed, focus time, friends invited, habit check-ins. Two of the six reward commercial behaviour rather than the user's life. — [TickTick blog](https://blog.ticktick.com/?p=1055)
- RULE [S]: Past habit days can be ticked or unticked on the calendar. — [TickTick blog](https://blog.ticktick.com/?p=37)
- USER [V]: One reviewer likes the score because it compares "productivity" with other users. That value disappears in a single-user app. — [App Store feed, 2021-08-02](https://itunes.apple.com/us/rss/customerreviews/page=1/id=626144601/sortby=mosthelpful/json)
- Conflict: a third-party review gives exact deductions (−5 missed deadline, −2 postponement). I found no official support for these. Do not use them. — [toolstack.io, S](https://toolstack.io/tools/ticktick)

**Habitica (from its open-source code)**
- RULE [V]: Each task has a hidden value clamped between −47.27 and +21.27. Each score changes it by 0.9747^value. Neglected tasks turn "redder" and pay more; well-kept tasks pay less. — [scoreTask.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/ops/scoreTask.js)
- RULE [V]: XP = delta × 6 × difficulty × intelligence bonus × critical hit. Gold = delta × difficulty × perception bonus × critical hit. The streak bonus on gold is +1% per streak day, with a minimum of +1 gold. — [scoreTask.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/ops/scoreTask.js)
- RULE [V]: XP to next level: 25 × level below level 5, 150 at level 5, then round((0.25L² + 10L + 139.75)/10) × 10. — [statHelpers.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/statHelpers.js)
- [CALC]: That is 260 XP at level 10, 1,260 at level 50 and 3,580 at level 99. A fresh Easy task pays about 6 XP, so level 50 needs about 28,740 XP in total.
- RULE [V]: Maximum health is 50. — [constants.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/constants.js) A missed Daily costs HP = delta × difficulty × 2 × constitution modifier, with at least 1 HP lost. — [scoreTask.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/ops/scoreTask.js)
- [CALC]: With no constitution, a missed Easy Daily costs 2 HP when neutral, 3 at value −20, and 6 at the floor; a Hard one costs 4 to 13. Missing ten neutral Easy Dailies costs 20 of 50 HP, so three such days kill the character.
- RULE [V]: On death the user returns with 50 HP but loses all XP toward the next level, all gold, one level and one stat point. The code also selects an equipment item to lose. — [revive.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/ops/revive.js)
- RULE [V]: Partly completed checklists reduce the damage in proportion. Overdue to-dos do **not** cost HP; they only become worth more. Resting (pause damage) skips Daily damage. A day with every Daily done gives a one-day buff of half the user's level to all stats. — [scoreTask.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/ops/scoreTask.js), [cron.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/server/libs/cron.js)
- USER [V]: A reviewer still takes damage for a Daily that should not be done that day (no brushing after a dental procedure) and asks for an exception state. — [App Store feed, 2022-03-10](https://itunes.apple.com/us/rss/customerreviews/page=1/id=994882113/sortby=mosthelpful/json)
- USER [V]: Another had over 1,000 gold with "literally nothing to spend it on". — [App Store feed, 2024-04-15](https://itunes.apple.com/us/rss/customerreviews/page=1/id=994882113/sortby=mosthelpful/json)
- USER [V]: A happy user wanted to see **how many times** a chore was done, not only its streak. — [App Store feed, 2019-06-14](https://itunes.apple.com/us/rss/customerreviews/page=1/id=994882113/sortby=mosthelpful/json)
- USER [V]: "Better than your average todo list apps", but it adds "a whole layer of things to take into consideration". — [HN, 2023](https://news.ycombinator.com/item?id=36746590) Another names missing offline support and downtime as the biggest problems. — [HN, 2024](https://news.ycombinator.com/item?id=39836746)

**Duolingo**
- VENDOR [V]: Separating the streak from the daily goal, so one lesson keeps the streak, gave +3.3% Day-14 retention, +1% daily active learners, and +10.5% daily learners on a streak within 20 days (+19% among new learners). **Trade-off:** fewer learners reached their daily goal. — [Duolingo blog, Nov 2020](https://blog.duolingo.com/improving-the-streak)
- VENDOR [V]: Weekend Amulet (weekend off without losing the streak): 4% more likely to return a week later and 5% less likely to lose the streak. Streak Wager (bet on 7 more days): +14% Day-7 retention. — [Duolingo blog, May 2017](https://blog.duolingo.com/how-streaks-keep-duolingo-learners-committed-to-their-language-goals)
- VENDOR [V]: Allowing two streak freezes at once: +0.38% daily active learners. Milestone animation: +1.7% chance that a new learner is still active 7 days later. Going from day 2 to 3 is a 50% gain, but day 200 to 201 is only 0.5%, so milestones carry long streaks. — [Duolingo blog, May 2024](https://blog.duolingo.com/duolingo-streak-research/)
- VENDOR [V]: More than 600 streak experiments. Tying streaks to XP confused people. Changing "continue" to "commit to my goal" raised retention. A streak cannot rescue a weak product. — [Lenny's Newsletter](https://www.lennysnewsletter.com/p/behind-the-product-duolingo-streaks)
- RULE [S]: A freeze must be bought before the missed day. A lost streak can be repaired with gems. A 2026 "Streak Revival" event let some users recover old streaks. Prices, limits and time windows conflict between sources, and Duolingo's own help page would not load for me. — [Duolingo help](https://www.duolingo.com/help/what-is-a-streak), [third-party guide](https://myspanishtravels.com/duolingo-streak/)
- RULE [S]: In July 2025 hearts (lost on mistakes) became energy (25 units, spent on every exercise). — [Duolingo blog](https://blog.duolingo.com/duolingo-energy/), [coverage](https://www.aol.com/news/duolingo-bringing-energy-language-learning-120004759.html)
- USER [V]: A 2,000+ day user finished the course years ago and does one lesson a day "to keep the bird happy". — [HN, 2025](https://news.ycombinator.com/item?id=45426277)
- USER [V]: A user forced himself to do it daily until he "lost the love of learning the language". — [HN, 2021](https://news.ycombinator.com/item?id=27835123)
- USER [V]: A user who knew the streak was already dead came back days later than necessary, and asks for a "streak hibernate". — [HN, 2023](https://news.ycombinator.com/item?id=36806553)
- STUDY [V], qualitative (357 forum posts with 30,618 comments, 15 interviews): misuse of XP and leagues reduced learning, caused anxiety and self-blame, and normalised cheating. Causes included easy XP loopholes and league demotion. Advice: make gamification optional, reward effort and difficulty, close loopholes. — [arXiv 2203.16175](https://ar5iv.labs.arxiv.org/html/2203.16175)

**Finch**
- RULE [S]: The streak counts opening the app. It can be repaired with in-app stones, a free repair is earned every 3 adventures (store up to 2), and Pause Mode freezes it. — [Finch help](https://help.finchcare.com/hc/en-us/articles/37780736136205-Understanding-Streaks), [Pause Mode](https://help.finchcare.com/hc/en-us/articles/37936144770701-Pause-Mode) (the first page returned 403 when I tried to open it)
- Review [V]: Missed goals or long absences bring encouragement, not punishment. The author still found setup exhausting, felt she was "performing wellness", and spent more time in the app than on the habits. A second user stopped at around four months. — [Slate, Sept 2026](https://slate.com/technology/2026/09/finch-app-self-care-wellness-review.html)
- USER [V], the most useful single review found: after two years, friends had all quit because nothing grew, and people "just check the to do list" for coins without doing the task. The reviewer asks for an **optional photo as proof**, partly so people can "look back to see what they did". — [App Store feed, 2026-01-15](https://itunes.apple.com/us/rss/customerreviews/page=1/id=1528595748/sortby=mosthelpful/json)

**Loop Habit Tracker**
- RULE [V]: new score = old score × m + today's value × (1 − m), where **m = 0.5^(√frequency / 13)**. — [Score.kt](https://raw.githubusercontent.com/iSoron/uhabits/dev/uhabits-core/src/commonMain/kotlin/org/isoron/uhabits/core/models/Score.kt)
- [CALC]: The half-life is 13 days for a daily habit and about 34 days for a weekly one. Perfect daily practice gives 80% at 30 days, 96% at 60 and 99% at 90. One miss takes 80% to 76%, or 99% to 94%. A full week off takes 99% to 68%.
- RULE [V]: Skipped days leave the score unchanged. Number habits earn partial credit. For non-daily habits the counting window is doubled to forgive irregular days. — [ScoreList.kt](https://raw.githubusercontent.com/iSoron/uhabits/dev/uhabits-core/src/commonMain/kotlin/org/isoron/uhabits/core/models/ScoreList.kt); skips also keep the streak — [Loop FAQ](https://github.com/iSoron/uhabits/discussions/689)

**Streaks (iOS)**
- RULE [S]: Tasks linked to Apple Health complete themselves. An optional "2-day rule" forgives one missed day. — [App Store](https://apps.apple.com/us/app/streaks/id963034692)
- USER [V]: A long-time owner says pausing used to keep streaks, then stopped doing so: "I liked this app BECAUSE I could pause things". — [App Store feed, 2024-01-01](https://itunes.apple.com/us/rss/customerreviews/page=2/id=963034692/sortby=mosthelpful/json)
- USER [V]: Others report a streak reset when back-filling a multi-check task, and ask for the day to end at 2 am. — [2018-06-18](https://itunes.apple.com/us/rss/customerreviews/page=3/id=963034692/sortby=mosthelpful/json), [2026-09-26](https://itunes.apple.com/us/rss/customerreviews/page=1/id=963034692/sortby=mosthelpful/json)

**Strava**
- RULE [V]: The streak is **weekly**: one activity of at least 60 seconds between Monday and Sunday, manual entries included. A missed week can be restored by uploading the activity later. Milestones come at 10, 15 and 25 weeks and at 1, 2 and 3 years. The banners cannot be turned off. — [Strava support](https://support.strava.com/en-us/articles/15401580-streaks-on-strava)

**Forest**
- RULE [S]: A focus session grows a tree, which withers if the user leaves during a strict session. In a group session, one person leaving kills everyone's tree. Real-tree planting is capped at 5 for paying users. One user complained that opening a dictionary for homework killed the tree. — [Forest](https://forestapp.cc/), [review](https://makeheadway.com/blog/forest-app-review/)
- USER [V]: One reviewer dropped to 1 star when withering was removed on iOS, because the stake "was the whole point". So a small loss that lasts one session can be wanted. — [App Store feed, 2025-10-21](https://itunes.apple.com/us/rss/customerreviews/page=3/id=866450515/sortby=mosthelpful/json)
- USER [V]: "Thousands of coins and absolutely nothing to spend them on". — [App Store feed, 2026-10-18](https://itunes.apple.com/us/rss/customerreviews/page=3/id=866450515/sortby=mosthelpful/json)

**Beeminder**
- RULE [S]: The user commits to a rate line; falling off it charges real money, and the pledge rises ($5, $10, $30…). After derailing there is a week of buffer, and an email asks whether the derailment was legitimate. — [Beeminder FAQ](https://beeminder.com/faq), [wiki](https://wiki.beeminder.com/what-is-beeminder.html)
- USER [V]: One developer lists it among systems "all abandoned within weeks". — [HN, 2026](https://news.ycombinator.com/item?id=46701895)

**Fabulous**
- RULE [S]: Themed journeys teach routines ("rituals"), mostly behind a subscription. — [Healthline](https://www.healthline.com/healthy/fabulous-app-review)
- USER [V]: After a month or two the daily notifications were "more irritating than helpful", followed by a billing dispute. — [App Store feed, 2023-03-12](https://itunes.apple.com/us/rss/customerreviews/page=2/id=1203637303/sortby=mosthelpful/json)

**LifeUp and Do It Now**
- RULE [S]: LifeUp (Android) has attributes, custom skills, XP, coins, user-defined rewards and penalties. Its formula was not found. — [Patreon page](https://www.patreon.com/lifeupapp)
- USER [S]: Reviews praise the motivation but complain about the learning curve; one says it is "way too complicated for me". The search summary did not say which listing the quote came from. — [likely source: review mirror](https://android-stats.com/d/net.sarasarasa.lifeup/reviews)
- RULE [S]: Do It Now links each task to skills and characteristics, with three sliders: **difficulty, importance, fear**. Overdue tasks can auto-fail or **auto-skip**. — [App Store](https://apps.apple.com/us/app/id6736373447)
- USER [S]: One user asked for "a consistent way of rating my tasks" so the XP is appropriate. This suggests manual rating is itself a burden. The exact post was not identified. — [likely source: community forum mirror](https://pol1.lr.ggtyler.dev/r/doitnowrpg)

**SuperBetter**
- STUDY [V]: Randomised trial, 283 adults with significant depression symptoms, 10 minutes a day for a month. Both versions beat a waiting list: d = 0.67 at the end and 1.05 at follow-up. The therapy-based version did no better than the general one. The authors urge caution because of **high attrition** and a self-selected, motivated sample. The comparison was with waiting, not with a non-game app, so it does not show that the game elements caused the gain. — [Europe PMC record 26182069](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=ext_id:26182069&resultType=core&format=json)

### Inferences
- Paying XP for *adding* tasks (Todoist, TickTick) is the easiest exploit: create and tick trivial tasks.
- Habitica's "neglected tasks pay more" rule is a clever non-punishing way to reward finishing something old. It also rewards letting tasks rot, so cap it.
- Todoist hides point values and Habitica's need source code to find. An app whose promise is "real work, real level" can stand out by showing exactly why each XP was awarded.
- A "skipped on purpose" state removes one reason to tick falsely.

### Gaps
- Todoist and TickTick point values are not published.
- Current Duolingo freeze and repair prices, limits and the "perfect streak" experiment result could not be confirmed. League experiment results were not found.
- LifeUp and Do It Now XP formulas were not found.

---

## 2. Known failures and backlash, and what changed

### Takeaway
The same story repeats: a consecutive-day counter works, then makes people act for the counter, then the company adds slack. Research supports both halves. Broken streaks lower later engagement, and removing GitHub's counter reduced streak-chasing.

### Cited Findings

**GitHub's streak counter (removed May 2016)**
- STUDY [V]: 433,138 developers. Among streaks of at least 14 days, the share passing 100 days fell from 4.4% to 2.0%. The average length of such streaks fell from about 26 to 22 days. In streaks of 60+ days, days with a single contribution fell from 36% to 32%. — [arXiv 2006.02371](https://ar5iv.labs.arxiv.org/html/2006.02371)
- STUDY [V]: Weekend activity fell too, but **the raw change was tiny**: 21.88% to 21.79% of contributions for everyone, and 24.33% to 23.99% for people on 20+ day streaks. — [arXiv 2006.02371](https://ar5iv.labs.arxiv.org/html/2006.02371)
- The authors link streak chasing to low-value contributions and possible burnout. They saw only the removal, not the introduction, so the reverse effect is not proven. — [arXiv 2006.02371](https://ar5iv.labs.arxiv.org/html/2006.02371)

**Broken streaks in general**
- STUDY [S]: Seven studies: showing an intact streak raises later engagement compared with showing a broken one. The effect is **stronger when people blame themselves** and **weaker when the streak can be repaired**. — [Silverman & Barasch, J. Consumer Research 2023](https://www.colorado.edu/business/faculty-research/2023/04/19/or-track-how-broken-streaks-affect-consumer-decisions)
- Author advice [S]: Do not draw attention to the broken streak; offer another way to continue. — [University of Delaware](https://udel.edu/udaily/2024/march/power-of-streaks-motivation-jackie-silverman)

**Habitica**
- STUDY [S]: Study 1 was one user interviewed in depth; Study 2 was 45 users over two weeks. **Every participant** had some counterproductive effect. A leading example was being **punished in especially productive periods**, because there was no time to tick tasks. Perceived unfairness predicted changes in motivation. I could not open the paper. — [Diefenbach & Müssig 2019](https://epub.ub.uni-muenchen.de/77668)
- [S]: Reviews say the pause feature is hard to find and that party members suffer for one person's miss. The harshest wording comes from a competitor. — [WhistleOut](https://www.whistleout.com/CellPhones/Apps/habitica-app-review), [competitor page](https://habi.app/insights/habitica-alternatives/)

**Snapchat streaks**
- STUDY [S]: 2,483 early adolescents (mean age about 13.5). Problematic phone use and fear of missing out were linked to streaks, but the relationship was **weak** and correlational. — [van Essen & Van Ouytsel 2023](https://asu.elsevierpure.com/en/publications/snapchat-streakshow-are-these-forms-of-gamified-interactions-asso)
- RULE [S]: Snap added one free restore in March 2023, then paid restores. — [Snap newsroom](https://newsroom.snap.com/keep-the-streak-with-restore), [Engadget](https://www.engadget.com/snapchat-streak-restore-095639485.html?src=rss)

**Apple Activity rings**
- [V]: Before watchOS 11 (2024) one missed day ended the streak. Rings can now be paused for up to 90 days without losing it. — [9to5Mac](https://9to5mac.com/2024/07/16/close-your-ringsbut-in-watchos-11-its-okay-if-you-dont/)
- [S]: Goals can also differ by weekday. One reviewer describes the change as coming "after 9 years". — [MacRumors](https://www.macrumors.com/2024/06/18/watchos-11-custom-activity-goals-different-days), [iMore](https://www.imore.com/health-fitness/apple-watch/after-9-years-apple-has-finally-added-the-apple-watch-feature-weve-been-begging-for-rest-days-are-here-and-they-wont-break-your-award-streaks)

**Duolingo energy**
- USER [S]: A writer quit after 700+ days; a petition describes anxiety at running out mid-lesson. — [Android Authority](https://www.androidauthority.com/quitting-duolingo-energy-system-3599842/), [petition](https://www.change.org/p/duolingo-hearts-not-energy)

**A newer trend: apps without chains**
- [V]: Developers now sell the absence of streaks: a weekly rate with a monthly allowance of grace days ([HN, Oct 2026](https://news.ycombinator.com/item?id=50165708)), and a "consistency score" instead of a streak ([HN, June 2026](https://news.ycombinator.com/item?id=48697301)). These are makers' claims, not proof of results.

### Inferences
- Every large product here moved toward *more* slack, never less. Starting with slack is the lower-risk choice.
- Manual pause fails exactly when it is needed, because people forget it. A better default is to detect the absence and ask on return.
- "No punishment" must include invisible punishment: a reset to zero, a red badge, or a "you lost" message.

### Gaps
- No product publishes how many people quit *because* a streak broke.
- Reddit discussions could not be read.

---

## 3. Achievement and career logging tools

### Takeaway
Forgetting is a well-described problem, and good automatic capture exists for *traces* (commits, tickets, app time). What is missing everywhere is the part that matters later: why it was hard, what changed, and what the person learned. Tools for that part rely on discipline, which is the thing that fails.

### Cited Findings

**The pain, in users' words**
- [V]: Julia Evans: "wait, what *did* I do in the last 6 months?" It is usually a memory problem, not a lack of work, and fuzzy work such as refactoring is lost first. Many people update every two weeks; she prefers one long session every 6 to 12 months. — [jvns.ca](https://jvns.ca/blog/brag-documents/)
- USER [V]: "I consistently find that I've done a _lot_ more than I remember." — [HN, 2024](https://news.ycombinator.com/item?id=38830179)
- USER [V]: Monthly demos became a routine of crawling the version history to work out what had been done. — [HN, 2019](https://news.ycombinator.com/item?id=20667272)
- USER [V]: Weekly "snippets" at Google fixed it: before them, "I'd just forget most of them". — [HN, 2016](https://news.ycombinator.com/item?id=12178241)
- USER [V], a real barrier: "I've tried the brag document but I just can't do it… i hate that crap." The word "brag" puts some people off. — [HN, 2025](https://news.ycombinator.com/item?id=44159987) Another keeps a daily journal, not a brag document, and finds it does the job. — [HN, 2023](https://news.ycombinator.com/item?id=38828037)

**What is automatic and what must be typed**

| Tool | Captured automatically | Typed or decided by the user | Notes |
|---|---|---|---|
| BragDoc CLI [V] | Local git commits; with GitHub CLI also merged PRs and optionally issues. Runs on a schedule. An LLM scores and summarises. | Setup per repository, choice of LLM | Can run fully local with Ollama. [README](https://cdn.jsdelivr.net/npm/@bragdoc/cli@1.5.1/README.md) |
| Whatdidido [V] | Jira or Linear tickets in a date range, summarised | The review itself | The author lost days each year searching tickets. No user comments. [HN copy](https://hn.svelte.dev/item/45722077) |
| BragBook, Bragduck, Bragbooq [S] | GitHub, Jira, Linear items | Context, impact | Early products. BragBook had [0 reviews and 3 followers](https://www.producthunt.com/products/bragbook/reviews) [V] |
| Lattice review drafts [V] | 1:1s, feedback, goals, updates, past reviews. **Cites the source of each claim, gives a confidence score, and flags "Needs more context" when data is thin.** | Final judgement, rating, submission | July 2026. A customer: "almost impossible to remember everything you accomplished". [Lattice](https://lattice.com/blog/introducing-evidence-based-review-drafts) |
| 15Five [S] | Slack, Jira, GitHub data for drafts | Editing | [Trade press](https://completeaitraining.com/news/15five-adds-ai-features-to-automate-performance-reviews-and/) |
| Culture Amp [S] | Pulling from GitHub or Jira not confirmed | | [G2](https://www.g2.com/compare/culture-amp-vs-lattice-vs-15five) |
| Sunsama shutdown [V] | Time worked, finished and unfinished tasks, drafted highlights with AI summaries | Star, edit, add; an emoji and a line starting "Today was…" | [Help](https://help.sunsama.com/docs/daily-shutdown) |
| Akiflow rituals [S] | Completed tasks, time stats | A day rating; suggested 10–15 min daily and 20–30 min weekly | [Akiflow](https://akiflow.com/features/rituals) |
| Reclaim [S] | Not a tracker: it schedules calendar time | | [Hubstaff list](https://hubstaff.com/blog/best-ai-time-tracking-software/) |
| WakaTime [S] | Coding time by editor plugin | Goals | Cloud service. [Features](https://wakatime.com/features) |
| Rize [S] | Active app, window title, URL; daily, weekly or monthly AI reports | Correct the categories | [Rize](https://rize.io/features/automatic-time-tracking) |
| RescueTime [V] | Browser and app time | Categories | Cloud; free plan shows 3 months only. [Competitor's comparison](https://activitywatch.net/blog/activitywatch-vs-rescuetime/) |
| ActivityWatch [V] | Apps and websites, Windows and Android included | Categories | Local, free, open source. [Same page](https://activitywatch.net/blog/activitywatch-vs-rescuetime/) |
| Day One [V] | Location and weather on new web entries; "On This Day" with optional notification | The entry | [Guide](https://dayoneapp.com/guides/tips-and-tutorials/on-this-day-view/), [Sept 2025 web release](https://dayoneapp.com/releases/on-this-day-now-available-on-web/) |
| Notion career templates [S] | Nothing | Everything: date, description, type, project | [Example](https://geekempowered.substack.com/p/transitioning-careers-track-your) |
| Teal, Huntr, Careerflow [S] | Job details | The career history that tailored CVs are built from | [Teal](https://tealhq.com/post/teal-review) |

**Feedback on these tools**
- USER [V]: Day One's "On This Day" is loved: "amazed with how far I've come" ([2022-04-15](https://itunes.apple.com/us/rss/customerreviews/page=1/id=1044867788/sortby=mosthelpful/json)). A 12-year user calls it "probably my favorite feature" and is annoyed it moved from one tap to several ([2026-04-12](https://itunes.apple.com/us/rss/customerreviews/page=2/id=1044867788/sortby=mosthelpful/json)).
- [S]: Reviewers found Teal's AI bullet points "generic statements", weak at using real work experience. — [Resume Genius, a competitor](https://resumegenius.com/reviews/teal-resume-builder-reviews)

**What happened to earlier products**
- [V]: **Polywork** (timeline of activities plus role badges, $44.5M raised) announced closure on 30 Dec 2024 and shut on 31 Jan 2025. Growth stalled, and a 2023 pivot to personal websites did not work. — [rip.so](https://rip.so/polywork.html); [Business Post, S](https://www.businesspost.ie/article/stripe-backed-irish-linkedin-challenger-polywork-to-close/)
- [V]: **I Done This** (daily email: what did you get done?): its home page now redirects to Anyreach, which says 796 articles are preserved "as I Done This becomes part of Oz". Whether the original product still runs is not stated. — [Anyreach](https://oz.anyreach.ai/blog)

### Inferences
- A task app already holds the best raw material, because it knows what was planned, finished and when. It only needs to ask one short question at the right moment: the end of a project or a hard task.
- Copy Lattice's honesty rule: every sentence in a generated summary links to a real item, and thin data produces a question instead of filler.
- Two career-log services disappeared or were absorbed. A log meant to last a career should be exportable in open formats.
- Name it history, journal or trophies, not "brag".

### Gaps
- Timing, Reflect and LinkedIn: no useful source found. A survey on how often people update LinkedIn was not found.
- No independent user reviews found for the commit-to-review tools.
- No study found that compares automatic with manual achievement logging.

---

## 4. Recap features

### Takeaway
Recaps are loved because they need no work, tell people something about themselves they did not know, and give an identity rather than a table. Weekly and monthly versions now exist and are growing. Locking a recap behind payment causes anger.

### Cited Findings
- Expert opinion [S]: Wrapped works through self-discovery, belonging and sharing. These are commentators' views, not experiments. — [NPR](https://www.npr.org/transcripts/1218100638), [Univ. of Virginia](https://news.virginia.edu/node/385601)
- [V]: Spotify launched **weekly** listening stats on 6 Nov 2025: top artists and songs over a rolling **four-week** window, plus one special highlight each week (a milestone, a discovery). Free users get it too. — [Spotify](https://newsroom.spotify.com/2025-11-06/spotify-new-feature-listening-stats/)
- [S]: Apple Music has had a monthly Replay since 2024; YouTube Music has seasonal recaps. — [TechCrunch](https://techcrunch.com/2025/11/06/spotify-now-lets-you-see-weekly-listening-stats/)
- [S]: Duolingo's 2025 edition shows lessons, XP, minutes and streak, compares them with others, assigns a "learner style", and ends in one shareable card. — [Android Authority](https://www.androidauthority.com/duolingo-year-in-review-2025-3621782), [Duolingo](https://blog.duolingo.com/year-in-review-behind-the-scenes) The personal version continues each December [V]. — [Duolingo 2026](https://blog.duolingo.com/2026-year-in-review/)
- [S]: Strava put its 2025 Year in Sport behind an $80-a-year subscription, and users objected. — [road.cc](https://road.cc/content/news/strava-year-sport-now-only-subscribers-317425), [T3](https://www.t3.com/tech/dear-strava-we-have-a-paywall-problem-thats-gone-a-step-too-far) Not everyone cared: in one forum thread only the original poster clearly objected [V]. — [TrainerRoad](https://www.trainerroad.com/forum/t/strava-now-charging-for-the-end-of-year-recap/78728)
- [S]: Todoist made personal yearly reviews (2015, 2017–2021 found). I found **no** 2025 or 2026 edition. — [2019 edition](https://todoist.com/review/2019), [2017 write-up](https://medium.com/ten-timezones/todoist-year-in-review-2017-f37c4627b759)
- [V]: Any.do's "2026 Wrapped" shows only totals for all users plus a bingo card ("finished a task before 6 a.m."). It has no personal statistics. — [Any.do](https://www.any.do/blog/anydo-2026-wrapped/)
- [S]: GitHub Skyline lives on as an open-source command-line tool that makes a 3D-printable model of a contribution graph. A third party says the web version is down; I found no official notice. — [gh-skyline](https://github.com/github/gh-skyline)

### Inferences
- For one user, "compared with others" must become "compared with your past self".
- Spotify's pattern (a rolling four-week window refreshed weekly) is a good fit: a quiet week never produces an empty or shaming page.
- Any.do's 2026 edition suggests task apps still leave the personal recap underused.

### Gaps
- No reliable numbers on how many people open weekly compared with yearly recaps.
- GitHub Wrapped: only unofficial projects are known; none was verified.

---

## 5. Game design references: which translate to real life

### Takeaway
Cumulative levels, skill lines, quest logs and collections translate well. Steep exponential curves, scarcity and anything competitive break when input is self-reported.

### Cited Findings
- **RuneScape** [S]: XP between levels rises about 10.4% per level. Level 92 needs 6,517,253 XP, which is half of level 99's 13,034,431. The game compensates because higher-level activities pay far more XP. — [OSRS Wiki](https://oldschool.runescape.wiki/w/Experience) (403 when opened; the standard formula reproduces both totals in my recalculation)
- **Pokémon** [S]: The "medium fast" group uses total XP = level³, reaching 1,000,000 at level 100. — [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Experience)
- **D&D 5e** [V]: A hand-made table over 20 levels: 300, 900, 2,700, 6,500, 14,000 … 355,000. Early levels are quick. The step from level 10 to 11 (21,000) is larger than from 11 to 12 (15,000), so it is not a smooth curve. — [Roll20](https://roll20.net/compendium/dnd5e/Rules:Character%20Advancement)
- **Habitica** [V]: The cost per level grows quadratically (formula in section 1), only about 14-fold from level 10 to level 99 [CALC]. That is the gentlest curve of the four. — [statHelpers.js](https://raw.githubusercontent.com/HabitRPG/habitica/develop/website/common/script/statHelpers.js)
- **Quest log done as a real app** [V]: Quest Log has main and side quests, objectives, a progress trail and a dated journal, each quest saved as a Markdown file. — [F-Droid](https://f-droid.org/packages/de.huppke.questlog/)
- **Skill sheets done as real apps** [S]: LifeUp and Do It Now attach tasks to attributes and skills. — [LifeUp](https://www.patreon.com/lifeupapp), [Do It Now](https://apps.apple.com/us/app/id6736373447)

### Inferences

| Game element | In real life | Why |
|---|---|---|
| Lifetime XP that never falls | Works | It matches the truth: work done stays done |
| Gentle curve (Habitica-like, or total XP = level³) | Works | Real output is roughly steady, so each level should take somewhat longer, not many times longer |
| Exponential curve (RuneScape) | Breaks | Human output does not grow 10% per level, so late levels would take years |
| Skill levels | Work if fed by finished tasks | They break if the user types in their own level |
| Badges for firsts and milestones | Work, best when tied to a real item | They break as counters ("1,000 tasks"), which invite splitting tasks |
| Quest log and codex | Work very well | They double as project history |
| Fixed character stats (IQ-style) | Break | False precision; show evidence and confidence instead |
| HP and death | Break | Punish illness and busy periods |
| Loot and currency | Fade | Need endless new content, which a solo developer cannot supply |
| Leaderboards | Break | Cheating, and no second user here |

- With one user, cheating harms only the meaning of the record. The answer is not policing but making honest logging easier: cap XP for tiny tasks, allow "skipped", and attach optional evidence (file, photo, link, commit).

### Gaps
- No study was found that compares level curves in real-life apps. The curve advice above is reasoning, not evidence.

---

## 6. Privacy-first and local-first alternatives

### Takeaway
Good local-first habit trackers, time trackers and RPG to-do apps exist, but each covers one slice. None found combines tasks, habits, levels and a lasting project history.

### Cited Findings
- [V]: **Quest Log** 0.3.0 (Oct 2026): no account, no network, no telemetry, Markdown files, ZIP export, adjustable day start, GPL-3.0. — [F-Droid](https://f-droid.org/packages/de.huppke.questlog/)
- [V]: **Life RPG** 0.5.1 (Oct 2026): quests at four difficulty levels, XP, coins, skill tree, streak milestones, weekly summaries, optional bets, widgets, GPL-3.0. Guilds and leaderboard need a server and are off by default. It does hold full network permission. — [F-Droid](https://f-droid.org/packages/com.arcom.life_rpg/)
- [V]: **Loop Habit Tracker**: open source; the FAQ recommends manual exports because Android's automatic backup can be unreliable. — [Loop FAQ](https://github.com/iSoron/uhabits/discussions/689)
- [V]: **ActivityWatch**: time data stays on the device; runs on Windows and Android. — [ActivityWatch](https://activitywatch.net/blog/activitywatch-vs-rescuetime/)
- [V]: **BragDoc** can use a local model so no data leaves the machine. — [README](https://cdn.jsdelivr.net/npm/@bragdoc/cli@1.5.1/README.md)
- USER [V]: "There's ONE thing that such an app cannot do: lose data." (after a sync failure) — [Streaks feed, 2023-07-10](https://itunes.apple.com/us/rss/customerreviews/page=3/id=963034692/sortby=mosthelpful/json)

### Inferences
- Quest Log is the closest existing product in spirit and worth trying before designing the quest screens.
- For a record meant to last years, visible backup and plain export are part of the trust, not extras.

### Gaps
- Long-term user feedback for Quest Log and Life RPG was not found; both are young (versions 0.3 and 0.5).

---

## 7. Vietnamese products and discussions

### Takeaway
Vietnamese career advice describes the same forgetting problem and gives practical formats. I found no Vietnamese product that solves it, and no Vietnamese survey that measures it.

### Cited Findings
- [V]: CareerLink (14/08/2026) says "trí nhớ nghề nghiệp phai theo tuần", with numbers lost first. It proposes a work journal of **four one-line fields**: work done, measurable result, difficulty and how it was handled, colleagues involved. Rhythm: rough notes right after a task, then 15 minutes at the weekend to add figures. — [CareerLink, work journal](https://www.careerlink.vn/cam-nang-viec-lam/?p=28862)
- [V]: CareerLink (11/08/2026), on year-end self-review: start an achievements file in January and update monthly "để không chỉ nhớ hai tháng cuối". Its table is task, measured result, **difficult context**, lesson. The context column is the one most often left empty and makes the biggest difference. — [CareerLink, self-review](https://www.careerlink.vn/cam-nang-viec-lam/su-nghiep-thang-tien/cach-tu-danh-gia-ban-than-cuoi-nam)
- [V]: An engineer's newsletter (15/12/2024): "Đừng để trí nhớ của bạn quyết định mức tăng lương!" Log 15 minutes every Friday or weekend, then pick highlights each quarter. — [Bryant Huỳnh](https://bryanthuynh.substack.com/p/self-assessment-de-tang-luong)
- [V]: A Viblo post on Duolingo praises freezes, since a missed day may be illness or lost internet, but warns against designing anxiety in order to sell the fix. Its point for product makers: returning and learning must be measured separately. — [Viblo](https://viblo.asia/p/duolingo-streak-vi-sao-nguoi-hoc-co-giu-chuoi-ymJXDZ0qJkq)
- [S]: ClickUp has Vietnamese brag-document pages, apparently translated marketing content. — [ClickUp](https://clickup.com/vi/blog/435450/brag-document)

### Inferences
- The four-field journal is a ready-made Vietnamese template for a "finish project" card. The app can fill in the first field and the dates by itself.

### Gaps
- No Vietnamese forum threads on forgetting achievements were found. Facebook groups and Voz, where they probably are, were not reached.
- I found no evidence of Vietnamese-language support in Habitica, and no Vietnamese-made RPG to-do app.

---

## 8. Final table: keep, adapt or avoid

The last column is my recommendation for a free, offline-first, single-user app with no social features and no punishment. The evidence is in the sections above.

| Mechanic | Product | What works | What fails | For this app |
|---|---|---|---|---|
| Decaying habit strength | Loop | One miss costs about 4–5 points, not everything; skips are neutral | "76%" says little without an explanation | **Keep.** Main habit measure; formula is public |
| Weekly streak with back-dating | Strava | Rest days are free; late entries count | One 60-second entry satisfies it | **Keep**, with the weekly target set per habit |
| Daily streak, tiny minimum | Duolingo | +3.3% Day-14 retention | Fewer daily goals met; done "for the bird" | **Adapt.** Secondary number; show best streak and total count, never "lost" |
| Freeze, repair, pause | Duolingo, Apple, Finch | Slack helps; repair softens a break | Manual pause is forgotten; selling repairs exploits anxiety | **Adapt.** Automatic, free, asked on return |
| "Skipped on purpose" | Loop, Do It Now | Honest data | Missing in Todoist, which led to a false tick | **Keep** |
| Adjustable day end (e.g. 2 am) | Quest Log | Fits late workers | A Streaks user asks for it | **Keep** |
| XP for adding tasks | Todoist, TickTick | Teaches capture | Easiest thing to farm | **Avoid** |
| XP by difficulty and importance | Habitica, Do It Now | Big work counts for more | Rating every task is a chore | **Adapt.** Good default, optional change, cap on tiny tasks |
| Bonus for old, avoided tasks | Habitica | Turns guilt into a reward | Can reward delay | **Adapt.** Small, capped |
| Points lost for overdue work | Todoist, TickTick | Some want a cost | Punishes busy and sick periods | **Avoid** |
| HP loss, death | Habitica | Some like stakes | Punished during productive periods | **Avoid** |
| Stake inside one focus session | Forest | One fan left when it was removed | Leaving for a dictionary kills the tree | **Adapt.** Opt-in; nothing earned earlier is lost |
| Coins and shop | Habitica, Forest, Finch | Early fun | Coins pile up; ticking just for coins | **Avoid** in version 1; unlock looks through real milestones |
| Pet or mascot that never suffers | Finch | Warm, forgiving | Notifications tire people; nothing grows after months | **Adapt.** Mascot reacts to real events, few notifications |
| Lifetime level, quadratic curve | Habitica | Always moving | Late levels feel empty | **Keep.** Never falls; show why each XP was given |
| Skills fed by tasks | LifeUp, Do It Now | A profile with meaning | Heavy setup | **Adapt.** Suggest the skill from the project |
| Leagues, comparison | Duolingo, TickTick | Motivates competitive people | Cheating, anxiety | **Avoid.** Compare with own past |
| Money pledge | Beeminder | Strong stake | A punishment by design | **Avoid** |
| Guided shutdown with a drafted summary | Sunsama | The user edits, does not write | A daily ritual is one more duty | **Adapt.** Weekly by default, about 2 minutes, skippable |
| Automatic traces from commits and files | BragDoc, ActivityWatch | No discipline needed | Shows activity, not meaning | **Adapt.** Local, opt-in, as evidence on a project |
| Claims linked to sources, "needs more context" | Lattice | Trustworthy summaries | Built for companies | **Keep** for profile and CV text |
| On This Day | Day One | Repeatedly praised in reviews | Hiding it several taps deep annoys | **Keep.** On the home screen |
| Rolling weekly recap plus yearly recap | Spotify, Duolingo | No effort, identity, surprise | Paywall anger | **Keep.** Compare with self, always free |
| Quest log with objectives and journal | Quest Log | Doubles as history | Young product | **Keep.** Core of project history |

## 9. Gaps that no product found here fills

These are gaps in what I found, not proof that nothing exists anywhere.

1. **From tick to story.** Task apps know what was finished but do not ask the one question that matters later. Achievement tools ask, but do not know what was finished.
2. **Capture at the moment of finishing.** Reviews happen daily, weekly or yearly. None found prompts at the end of a *project*, when context is freshest.
3. **The "why it was hard" field.** Automatic tools capture activity and numbers. CareerLink names difficult context as the most-skipped and most valuable part, and no automatic tool found collects it.
4. **Levels backed by evidence.** Existing RPG apps level up from ticks alone. None found lets a user tap a level and see the real projects, files and dates behind it.
5. **A profile that shows its confidence.** Lattice does this for company reviews. No personal app found does it for skills or thinking strengths.
6. **Work outside software.** Automatic capture centres on commits and tickets. Little exists for documents, designs, family, study or physical work.
7. **Rebuilding the past.** Tools start from installation day. None found helps to reconstruct earlier years from existing folders, file dates and calendars, apart from commit history.
8. **Personal recap in a task app.** Any.do's 2026 edition has no personal data, and no recent Todoist edition was found.
9. **A kind return.** Most apps focus on not leaving. Few design the first screen after two weeks away; Finch comes closest.
10. **All of it offline, free and exportable, in Vietnamese.** No product found combines these.
