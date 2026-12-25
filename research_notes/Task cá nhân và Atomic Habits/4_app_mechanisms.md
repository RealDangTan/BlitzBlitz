# How existing apps turn task and habit methods into features (checked 24 December 2026)

**Tags.** [OFFICIAL] = help page, store listing, vendor site or source code I opened. [REVIEW] = a user or press review I opened. [SEC] = seen only in a search summary; treat as a lead. [CALC] = my own arithmetic from a formula read at source. "Inferences" are mine.

**Limits.** App Store quotes come from Apple's public US review feeds, mostly sorted by "most helpful", which favours old and positive reviews. They show that an opinion exists, not how common it is. Reddit and Google Play were not read. Gamification (Karma, Habitica, Duolingo, Strava, Finch's streaks, money pledges) is in the earlier file `5_product_landscape.md` and is not repeated.

---

## 1. Atoms: how does the official Atomic Habits app work?

### Takeaway
Atoms turns the book into one sentence (action, cue, identity), a press-and-hold circle, and a one-day buffer on misses. Reviewers like the sentence and the hold gesture, and dislike the hard habit cap, the price and the compulsory blanks.

### Cited Findings
- **Creation.** The format is "I will [action], when [time], so that I can become [type of person]". — [REVIEW] [Entrepreneur](https://entrepreneur.com/business-news/james-clears-atoms-app-helps-build-atomic-habits/473491) Setup starts from prompts about interests, values and goals, then asks for time and place, then an identity. — [REVIEW] [Fortune](https://fortune.com/well/2024/02/14/atomic-habits-james-clear-app-goals-atoms/)
- **Size.** The site promises help to "start at the right size" and to level habits up as you progress. — [OFFICIAL] [Atoms](https://atoms.jamesclear.com) I found no published rule for when it suggests a harder or easier version.
- **Completion.** Hold the circle; it grows and the phone vibrates. — [REVIEW] [feed, 2024-09-21](https://itunes.apple.com/us/rss/customerreviews/page=1/id=6474421906/sortby=mosthelpful/json) Sounds were added in December 2024 and can be turned off. — [OFFICIAL] [version history](https://apps.apple.com/us/app/id6474421906)
- **Misses.** Clear says the streak stays alive after one missed day if you return the next day, and that the app does not punish. — [REVIEW] [Fortune](https://fortune.com/well/2024/02/14/atomic-habits-james-clear-app-goals-atoms/) It also shows a "don't miss twice" suggestion. — [REVIEW] [Sizmur](https://world.hey.com/luke.sizmur/my-atoms-review-1f3bd5df)
- **Back-dating.** At first only yesterday could be logged, and one user lost a streak by forgetting to log. — [REVIEW] [feed, 2024-03-15](https://itunes.apple.com/us/rss/customerreviews/page=4/id=6474421906/sortby=mosthelpful/json) Since January 2025 any past day can be logged or undone. — [OFFICIAL] [version history](https://apps.apple.com/us/app/id6474421906)
- **Later additions.** Daily goals with auto-log when the goal is met (June 2025) and **habit stacks built from existing habits** (October 2025). — [OFFICIAL] [version history](https://apps.apple.com/us/app/id6474421906)
- **Status.** Version 3.5.0 (16 February 2026) is the newest listed, so there has been no release for ten months. — [OFFICIAL] [App Store](https://apps.apple.com/us/app/id6474421906) It is still on sale and still being reviewed in December 2026. — [REVIEW] [feed](https://itunes.apple.com/us/rss/customerreviews/page=1/id=6474421906/sortby=mosthelpful/json)
- **Complaints** — all [REVIEW], from [page 1](https://itunes.apple.com/us/rss/customerreviews/page=1/id=6474421906/sortby=mosthelpful/json) unless linked:
  - The cap of six habits even when paying. One fan would accept advice but not a block (2025-10-04).
  - A stack will not advance past a twice-a-day habit until the whole day's goal is met, so brushing teeth in a morning stack breaks it (2025-12-15).
  - No separation between "3 times a week" and "remind me Mon/Wed/Fri" (2024-03-07).
  - A specific time was compulsory, although some cues are situations, such as sitting down bored (2024-03-04).
  - One person wanted to enter just the action, without the identity part (2026-03-06). Another needed [20 minutes for the first habit](https://itunes.apple.com/us/rss/customerreviews/page=2/id=6474421906/sortby=mosthelpful/json) (2024-02-26).
  - Editing a goal [blocks logging that day](https://itunes.apple.com/us/rss/customerreviews/page=3/id=6474421906/sortby=mosthelpful/json) (2026-01-01).

### Inferences
- The sentence works best as a scaffold: only the action required; cue and identity one tap away and skippable.
- Accept three cue types: a time, a place or situation, or "after [another habit]".

### Gaps
- No source confirms a "two-minute version" field in Atoms.

---

## 2. Loop Habit Tracker: the exact score, frequencies and skips

### Takeaway
Loop's score is a weighted average in which recent days count more. A miss costs a few points, a skip costs nothing, and rarer habits move more slowly. The code is public and small.

### Cited Findings
**Formula** — [OFFICIAL] [Score.kt](https://raw.githubusercontent.com/iSoron/uhabits/dev/uhabits-core/src/commonMain/kotlin/org/isoron/uhabits/core/models/Score.kt)

```
frequency  = repetitions / days          (3 times in 7 days = 0.4286)
multiplier = 0.5 ^ ( sqrt(frequency) / 13 )
score      = previousScore * multiplier + checkmarkValue * (1 - multiplier)
```

**What `checkmarkValue` is** — [OFFICIAL] [ScoreList.kt](https://raw.githubusercontent.com/iSoron/uhabits/dev/uhabits-core/src/commonMain/kotlin/org/isoron/uhabits/core/models/ScoreList.kt)
- Yes/no habit: `min(1, ticks in window / numerator)`. If the habit is less than daily, numerator and window are **both doubled**. So "3 times in 7 days" is judged as 6 ticks in the last 14 days, updated every day.
- Measurable "at least" habit: `min(1, total in window / target)`, so half the amount earns half the credit.
- Measurable "at most" habit: full credit up to the target, falling in a straight line to 0 at double the target. The score **starts at 100%**.
- A skipped day is left out of the window and the score carries over unchanged.

**Streaks.** Any 3 ticks within 7 days make that whole 7-day stretch count, and the days in between are filled automatically. Overlapping stretches are slid back to close gaps, "so that gaps are eliminated and streaks are maximized". — [OFFICIAL] [EntryList.kt](https://raw.githubusercontent.com/iSoron/uhabits/dev/uhabits-core/src/commonMain/kotlin/org/isoron/uhabits/core/models/EntryList.kt)

**Other rules.** For measurable weekly or monthly goals, each skipped day also lowers the period's target. — [OFFICIAL] [EntryList.kt, development branch](https://raw.githubusercontent.com/iSoron/uhabits/dev/uhabits-core/src/commonMain/kotlin/org/isoron/uhabits/core/models/EntryList.kt) Skipping can be turned off. Yes/no habits must be phrased positively ("smoke-free day?"). — [OFFICIAL] [FAQ](https://github.com/iSoron/uhabits/discussions/689) Version 2.3.2 came out in October 2026; categories are listed as unreleased. — [OFFICIAL] [changelog](https://raw.githubusercontent.com/iSoron/uhabits/dev/CHANGELOG.md)

**Worked numbers** [CALC]

| Situation | Score |
|---|---|
| Daily, 7 / 14 / 21 days in a row | 31% / 53% / 67% |
| Daily, **30 days in a row** | **79.8%** (60 days 95.9%, 90 days 99.2%) |
| 30 days, then **one missed day** | **75.7%**; 4 more done days bring it back |
| 30 days, then **a missed week** | **54.9%**; 15 more done days bring it back |
| 30 days, then a missed month | 16.1% |
| 90 days, then one miss / a missed week | 94.0% / 68.3% |
| 30 days at half the daily amount | 39.9% |
| Set as daily but done Mon–Fri only, 13 weeks | 67.0% |
| 3×/week done perfectly: 30 days / 13 weeks | 57.1% / 94.9% |
| …next week only 2 of 3 / none | 94.3% / 88.1% (96.0% if all 3) |
| Weekly done perfectly: 30 days / 13 weeks | 41.2% / 82.8% |
| …then one missed week | 78.5% |

### Inferences
- The score fits a no-punishment app, but the raw number misleads: a perfect weekly habit shows 41% after a month. Show a word ("growing", "steady", "strong") or a ring, and scale the wording by frequency.
- Frequency must be honest. A weekday habit stored as daily levels off between about 67% and 75% and never gets higher [CALC].

### Gaps
- Loop's author states no scientific basis for the 13-day half-life in the files I read.

---

## 3. Habit mechanisms in other apps

### Takeaway
Streaks (iOS) has the most complete documented rule set. The most useful ideas: a target per period, a true "skipped" state, archive that keeps history, and a habit that never becomes overdue. No app I found tells the user a habit has stuck and can be retired.

### Cited Findings
**Streaks (iOS, version 11.6, November 2026)**
- Frequency: chosen weekdays; any N days per week, fortnight, month or year; set dates; every N days (up to 60); or **no schedule**, which is never missed and shows a monthly count instead of a streak. A week-long task counts its streak in weeks. — [OFFICIAL] [frequency](https://streaks.app/help/task-frequency/)
- Past days cycle by tap: done, missed, skipped. A skipped day keeps the streak. — [OFFICIAL] [frequency](https://streaks.app/help/task-frequency/)
- 2-Day Rule: one missed day does not reset the streak if the next is done; an icon warns on the second day. — [OFFICIAL] [n-day rule](https://streaks.app/help/n-day-rule/)
- Pause one task, one page or everything; paused days are recorded as skipped. — [OFFICIAL] [vacation mode](https://streaks.app/help/vacation-mode/)
- Archive frees a slot and keeps history. On restore, the gap counts as skipped. — [OFFICIAL] [archive](https://streaks.app/help/what-are-archived-tasks/)
- **Quit or limit:** a negative task starts each day complete; the user marks a slip. For "3 drinks a week" you must enter 4, because the 4th is the miss. — [OFFICIAL] [negative tasks](https://streaks.app/help/how-do-negative-tasks-work/)
- **Difficulty:** if a task is often missed, the app may suggest an easier goal; accept or ignore. **Forgotten ticks:** an optional prompt offers to mark yesterday. — [OFFICIAL] [suggestions](https://streaks.app/help/task-suggestions/)
- Reminder default: it learns when you normally complete the task. — [OFFICIAL] [automatic times](https://streaks.app/help/automatic-times/)
- Notes: one per day, plus a pinned note always visible. — [OFFICIAL] [notes](https://streaks.app/help/task_edit_notes/) Limit: 24 tasks, four pages of six. — [OFFICIAL] [support](https://streaks.app/help)

**TickTick Habit**
- Frequency: weekdays, N times a week, or a fixed interval. The log prompt can be switched per habit and includes mood icons. — [OFFICIAL] [blog, 2020](https://blog.ticktick.com/?p=24)
- Targets with units have three ways to tick: add a fixed amount, ask for the amount, or complete all. Sections: morning, afternoon, evening, other. Missed days can be filled from the calendar. Archive hides and can be restored. Habits can appear in Today and Next 7 Days. — [OFFICIAL] [Better Achieve Habits](https://help.ticktick.com/articles/7055781805944733696)
- A focus session can start from a habit. — [OFFICIAL] [Start a New Habit](https://help.ticktick.com/articles/7055781878401335296) I found no skip state in these help pages.

**Amazing Marvin** (best habit–task link found)
- A habit can appear as a task, in a strip at the top, in a bottom bar, or in the calendar. As a task, ticking either place updates both. **"It never piles up"**: a Mon/Wed/Fri habit missed on Monday waits for Wednesday; a weekly habit without set days follows you from day to day. — [OFFICIAL] [habits as tasks](https://help.amazingmarvin.com/amazing-marvin/adding-habits-and-showing-them-as-tasks)
- A letter grade covers the last 30 days. The developer dropped the percentage because users would not understand it. — [OFFICIAL] [grades](https://help.amazingmarvin.com/amazing-marvin/habit-grades-and-expectations)
- New "build" and "quit" habit types are marked "Coming soon"; only "just track it" works for new habits. — [OFFICIAL] [habits](https://help.amazingmarvin.com/amazing-marvin/habits)

**Others**
- **HabitKit:** goals like 3× a week or 20× a month; "a missed day is just an empty square". — [OFFICIAL] [HabitKit](https://www.habitkit.app/)
- **Everyday:** skip keeps the chain, and is also how non-daily habits are handled. — [OFFICIAL] [App Store](https://apps.apple.com/us/app/id1394150432)
- **Habitify:** swipe left to skip. — [OFFICIAL] [Skip](https://habitify.me/onboarding-instruction/use-skip) An unlogged day or a Fail ends the streak; a limit habit is marked successful at day's end if under the limit; Off Mode needs start and end dates and cannot be set in the past; habits can have an end condition with a celebration. — [SEC] [streaks](https://intercom.help/habitify-app/en/articles/6113621-streaks), [bad habits](https://intercom.help/habitify-app/en/articles/9388158-record-progress-on-bad-habits), [Off Mode](https://intercom.help/habitify-app/en/articles/6178415-off-mode), [end condition](https://intercom.help/habitify-app/en/articles/12469366-good-habit-setting-an-end-condition) (these pages returned errors)
- **Way of Life:** a diary note records what triggered a bad habit. — [OFFICIAL] [site](https://wayoflifeapp.com/)
- **Finch:** Pause Mode asks for a number of days, hides goals, and can end early. — [OFFICIAL] [Pause Mode](https://help.finchcare.com/hc/en-us/articles/37936144770701-Pause-Mode)
- **Beeminder:** a goal cannot be made easier, paused or archived sooner than **7 days** from now. — [OFFICIAL] [akrasia horizon](https://help.beeminder.com/article/45-what-is-the-akrasia-horizon)

**Links to tasks, cues, stacks and identity**

| Link | Found in |
|---|---|
| Identity | Atoms (in the sentence). None of the other apps documents it. |
| Cue | Atoms (time and place). Elsewhere only a reminder or time of day. |
| Stack | Atoms, from existing habits. Elsewhere only time-of-day groups. |
| Task | Marvin (shows as a task); TickTick (listed in Today) |

### Inferences
- Keep "skipped" (chosen) and "missed" (an empty day) apart in the data, without scolding.
- The off-by-one in Streaks' limit habits is a wording failure. Ask "allowed up to: 3" instead.
- The missing "this habit has stuck" moment suits an app about growth. Example: score high for 60+ days, then offer "move to Kept habits", keep the bubble and its count, stop asking daily.

### Gaps
- Finch's goal frequencies and Way of Life's exact skip and target rules were not confirmed at source.

---

## 4. Task side: Today, midnight, stale tasks

### Takeaway
There are three midnight philosophies: tasks **stay** (Things), **roll and later leave by themselves** (Sunsama), or **the day empties** (Microsoft To Do). None of the apps studied sets a hard limit on Today; the strongest brake is a visible sum of time.

### Cited Findings

| App | Unfinished at midnight | How stale tasks surface |
|---|---|---|
| **Things 3** | Stays in Today until finished — [REVIEW] [Apple editorial](https://apps.apple.com/us/story/id1437833715) | No automatic mechanism found |
| **Microsoft To Do** | My Day resets every night; unfinished tasks return to the Tasks list — [OFFICIAL] [support](https://support.microsoft.com/en-us/ToDo/my-day-and-suggestions) | They appear in suggestions (light bulb) next day; the user picks — same page |
| **Todoist** | Separate Overdue section with one Reschedule button for all — [OFFICIAL] [Today view](https://www.todoist.com/help/articles/plan-your-day-with-the-todoist-today-view-UVUXaiSs) | Nothing beyond that section found |
| **TickTick** | "Plan Your Day" steps through overdue and today's tasks **one by one**: reschedule, complete or delete — [OFFICIAL] [blog, 2020](https://blog.ticktick.com/?p=1332); current help no longer has a page for it | **Suggested Tasks**: Recently Added (undated); Postponed (over 2, 3 or 5 times); Long Overdue (over 7, 14 or 30 days); Upcoming (tomorrow or in 2 days). One tap adds to Today — [OFFICIAL] [help](https://help.ticktick.com/articles/7401564165023727616) |
| **Sunsama** | Rolls to the next day — [OFFICIAL] [rollover](https://help.sunsama.com/docs/getting-started/basics/task-rollover-and-recurring-tasks-the-basics); a badge counts consecutive days [SEC] | **Auto-archive after more than 4 consecutive days**; adjustable 1–14 or off. Tracking time or ticking a subtask prevents it. A notice shows how many moved — [OFFICIAL] [archive](https://help.sunsama.com/docs/usage-guides/archive) |
| **Amazing Marvin** | Optional rollover at midnight or a chosen hour. Tasks with a clock time stay put and ask — [OFFICIAL] [rollover](https://help.amazingmarvin.com/amazing-marvin/rollover-scheduled-tasks) | Delay Count from the **first** scheduled day: orange marks, red after 3 days; only completion clears them. A minimal style shows one mark for 1–10 days — [OFFICIAL] [delay count](https://help.amazingmarvin.com/amazing-marvin/procrastination-count) |
| **Akiflow** | Overdue tasks appear at the start of the next planning ritual — [OFFICIAL] [rituals](https://akiflow.featurebase.app/en/help/articles/0805246-rituals) | A skipped shutdown becomes step one next morning — same page |
| **NotePlan** | The user moves tasks forward by hand | The weekly list "resets", forcing a choice of what to carry — [OFFICIAL] [weekly planning](https://help.noteplan.co/article/160-weekly-planning) |

**How Today is limited**
- Sunsama asks "What do you want to get done today?", then **"What can wait?"** while showing predicted workload. — [OFFICIAL] [daily planning](https://help.sunsama.com/docs/daily-planning-the-basics) Its guide advises starting with 5–6 hours of work in an 8-hour day. — [OFFICIAL] [guide](https://www.sunsama.com/blog/the-official-daily-planning-guide)
- Marvin sums estimates at the top of the day and adds a **"+" when some tasks have none**. — [OFFICIAL] [estimates](https://help.amazingmarvin.com/amazing-marvin/duration-estimates)
- Things moves later work to This Evening, a quiet section at the bottom. — [OFFICIAL] [lists](https://culturedcode.com/things/support/articles/4001304/)

**Recurring tasks**
- Sunsama rolls a repeating task until its next copy arrives, but any edit keeps both. — [OFFICIAL] [rollover](https://help.sunsama.com/docs/getting-started/basics/task-rollover-and-recurring-tasks-the-basics) A request to stop this has been open since 2020, with 63 votes and new comments in December 2026: a missed chore should not double. — [REVIEW] [roadmap](https://roadmap.sunsama.com/improvements/p/option-to-not-rollover-incomplete-repeating-tasks)
- Todoist moves one task to its next date rather than stacking copies. — [OFFICIAL] [recurring completion](https://www.todoist.com/help/articles/complete-a-task-with-a-recurring-date-dmI6SVqdP) `every!` counts from the day you finish. — [OFFICIAL] [recurring dates](https://www.todoist.com/help/articles/introduction-to-recurring-dates) Things also offers "After Completion". — [OFFICIAL] [repeating](https://culturedcode.com/things/support/articles/2803564/)

### Inferences
- If late tasks sit at the top of Today, the list becomes the "mountain of shame" described in section 6. Showing a count ("4 from earlier days") with one tap to sort them is kinder.
- Marvin's count from the first scheduled date is honest, but red marks only completion can clear are a punishment. Keep the data; show it only while planning.

### Gaps
- A cap of three postponements in Todoist's changelog is one of its "we did not ship this" jokes, not a feature. — [OFFICIAL] [changelog](https://www.todoist.com/help/articles/changelog-HD3jJAtLd)

---

## 5. Task side: dates, review, next action, "won't do", auto-scheduling

### Takeaway
The best apps separate "when I will look at this" from "when it must be done". Review works when it is attached to each project and falls due by itself. "Won't do" is a finish, not a deletion.

### Cited Findings
**Start date versus deadline**
- **Things:** a start date means the day you want to begin; until then the task hides in Upcoming, then moves to Today. A deadline is separate and the task stays visible in Anytime. — [OFFICIAL] [scheduling](https://culturedcode.com/things/support/articles/2803579/)
- **Todoist:** date = when you plan to start; deadline = fixed cut-off, one-time only, paid plans. — [OFFICIAL] [deadlines](https://www.todoist.com/help/articles/introduction-to-deadlines-in-todoist-uMqbSLM6U)
- **OmniFocus:** three dates: defer (when available), planned (when scheduled), due (when it must be done). — [OFFICIAL] [inspector](https://support.omnigroup.com/documentation/omnifocus/universal/4.7.1/en/inspector/)
- **Marvin:** an option puts tasks due soon into today automatically; default is due tomorrow or earlier. Tasks the user placed elsewhere stay. — [OFFICIAL] [auto-schedule](https://help.amazingmarvin.com/amazing-marvin/auto-schedule-due-tasks)

**Someday**
- Things hides Someday items from active lists and suggests a look every couple of months. — [OFFICIAL] [lists](https://culturedcode.com/things/support/articles/4001304/) Marvin's Backburner does the same and releases items when a start date or dependency is met. — [OFFICIAL] [backburner](https://help.amazingmarvin.com/amazing-marvin/backburner)

**How review is prompted**
- **OmniFocus:** each project has its own interval. Default: **every week, first due one week after creation**. The inspector shows last and next review. — [OFFICIAL] [inspector](https://support.omnigroup.com/documentation/omnifocus/universal/4.7.1/en/inspector/)
- **Marvin:** a "Do weekly review" task appears on a chosen day (default Monday) and opens the user's own checklist. — [OFFICIAL] [weekly review](https://help.amazingmarvin.com/amazing-marvin/weekly-review) A review date can be attached to a single task, for example 10 days after tagging it "waiting". — [OFFICIAL] [review date](https://help.amazingmarvin.com/amazing-marvin/review-date)
- **Sunsama:** reminders default to Friday 3 pm (review) and Monday 8 am (planning). The review shows finished tasks and time, then drafts a summary to edit. — [OFFICIAL] [weekly planning](https://help.sunsama.com/docs/usage-guides/weekly-objectives/weekly-planning)

**Next action**
- **OmniFocus:** in a *sequential* project only the top action is available and the rest are blocked. New projects are *parallel* by default. The "First Available" view shows one action per project. — [OFFICIAL] [perspectives](https://support.omnigroup.com/documentation/omnifocus/universal/4.7.1/en/perspectives/)
- **Marvin** has work modes over the same list: a jar that draws one at random (put back allowed), a wheel, "This or That" between two tasks, a ball pit where **longer tasks are bigger balls**, and a short list that tops up. — [OFFICIAL] [work modes](https://help.amazingmarvin.com/amazing-marvin/work-modes-task-jar-wheel-random-suggested-and-truncate)
- **Marvin "Help me start!"** asks what is in the way, finds one small step, can start a short timer, then cheers. It can appear only on tasks delayed for a set number of days. — [OFFICIAL] [wizard](https://help.amazingmarvin.com/amazing-marvin/procrastination-wizard)
- All Marvin features are optional, including "frogs" (three [dread levels](https://help.amazingmarvin.com/amazing-marvin/eat-the-frog)); it advises [starting with few](https://help.amazingmarvin.com/amazing-marvin/how-to-pick-strategies). [OFFICIAL]

**Won't do**
- TickTick: "Won't Do" tasks go to their own list and can be restarted. — [OFFICIAL] [task details](https://help.ticktick.com/articles/7055782408586526720)
- Things: cancelled items go to the Logbook beside completed ones. — [OFFICIAL] [lists](https://culturedcode.com/things/support/articles/4001304/)
- OmniFocus: *Dropped* hides a project but keeps the record; *On Hold* pauses it. — [OFFICIAL] [perspectives](https://support.omnigroup.com/documentation/omnifocus/universal/4.7.1/en/perspectives/)

**Focus**
- TickTick: 25 minutes plus 5 minutes break, or a stopwatch. Focus starts from a task, a habit or the reminder pop-up. Extra time can be added, and the length corrected, afterwards. — [OFFICIAL] [focus](https://help.ticktick.com/articles/7055782010496745472)

**Auto-scheduling**
- Motion places tasks in the calendar. What does not fit is flagged "Could not fit". A missed repeating task becomes overdue and is not moved. — [OFFICIAL] [FAQ](https://www.usemotion.com/help/project-management/task/task-scheduling-faq)
- **Reclaim stepped back:** in version 2.0 (default for sign-ups after May 2026) it no longer creates a calendar event for every task. It recommends tasks as "Relevant Now" or "At Risk" inside protected time. — [OFFICIAL] [tasks overview](https://help.reclaim.ai/en/articles/16558552-reclaim-2-0-tasks-overview)
- Users who like Motion praise exactly the reshuffling. — [REVIEW] [feed, 2024-09-18](https://itunes.apple.com/us/rss/customerreviews/page=1/id=1580440623/sortby=mosthelpful/json) One left after a year because the phone did not notify him. — [REVIEW] [feed, 2024-02-08](https://itunes.apple.com/us/rss/customerreviews/page=1/id=1580440623/sortby=mosthelpful/json) A competitor's blog says supervising the scheduler defeats its purpose. — [SEC] [Carly](https://www.usecarly.com/blog/motion-ai-review/)

**Superlist** is active (updates to 8 December 2026). Since November, sub-tasks appear under their parent in Today. — [OFFICIAL] [updates](https://www.superlist.com/updates)

### Inferences
- A task with a date *range* can already mean start and deadline: start = when it enters Today, end = when it must be done. That saves a new field, if the screen words it that way.
- Reclaim's change suggests that recommending is easier to live with than placing. It is one company's decision, not proof.

### Gaps
- Evidence for *why* people dislike auto-scheduling was thin; the common "loss of control" claim is not well supported by what I could open.
- Todoist and Things: no built-in review prompt found.

---

## 6. What long-term users keep and what they abandon (anecdotal)

### Takeaway
Individual stories only. People keep Today, separate start and due dates, repeat-after-completion, and skip or pause. They drop Someday lists, tags, areas and elaborate set-ups. A review habit is valued but fragile.

### Cited Findings
**Kept**
- A Things user of many years relies on two features: separate When and Deadline dates, and repeat after completion. These stop him switching. — [REVIEW] [Gyford, 2025](https://gyford.com/phil/writing/2025/01/09/things)
- A Microsoft To Do user first hated the nightly reset, then loved it: older apps let tasks pile into a "mountain of shame" he avoided looking at. — [REVIEW] [HN, 2024](https://news.ycombinator.com/item?id=41268965) A reviewer agrees that the empty day helps him do more. — [REVIEW] [feed, 2019-09-10](https://itunes.apple.com/us/rss/customerreviews/page=2/id=1212616790/sortby=mosthelpful/json) **Contradicted by** another who must rebuild his list daily. — [REVIEW] [feed, 2022-10-17](https://itunes.apple.com/us/rss/customerreviews/page=2/id=1212616790/sortby=mosthelpful/json)
- A decade-long GTD user simplified his system; losing the weekly review hurt, and he rebuilt it. — [REVIEW] [HN, 2025](https://news.ycombinator.com/item?id=43134628)
- Marvin's random pick helps one user do put-off tasks. — [REVIEW] [HN, 2023](https://news.ycombinator.com/item?id=36273299)
- Sunsama's time tracking taught one user how long things really take. — [REVIEW] [HN, 2023](https://news.ycombinator.com/item?id=35855216) A press reviewer calls the over-commitment warning its best feature, worth paying for only if the ritual happens daily. — [REVIEW] [Asian Efficiency, 2026](https://www.asianefficiency.com/schedule-management/sunsama-review/)
- A user with chronic illness values Everyday's skip. — [REVIEW] [feed, 2026-04-10](https://itunes.apple.com/us/rss/customerreviews/page=1/id=1394150432/sortby=mostrecent/json)

**Abandoned or resented**
- The same Things user left Anytime and Someday unread for months, dropped Areas, Projects and Tags, and let tasks sit in Today for weeks. — [REVIEW] [Gyford, 2025](https://gyford.com/phil/writing/2025/01/09/things)
- One person quit GTD after five years: long queues, and a weekly review was too far away to see the big picture. — [REVIEW] [HN, 2012](https://news.ycombinator.com/item?id=3814292)
- An OmniFocus user is annoyed that Review also shows deliberately deferred items. — [REVIEW] [feed, 2024-02-02](https://itunes.apple.com/us/rss/customerreviews/page=1/id=1542143627/sortby=mosthelpful/json)
- A Streaks user added too many habits, stopped opening the app after a month, and came back later with six. — [REVIEW] [feed, 2024-04-30](https://itunes.apple.com/us/rss/customerreviews/page=6/id=963034692/sortby=mostrecent/json)
- A Marvin user was overwhelmed at first; turning features off fixed it. — [REVIEW] [feed, 2026-12-08](https://itunes.apple.com/us/rss/customerreviews/page=1/id=1314511546/sortby=mosthelpful/json)
- A habit-app maker with several 1,000-day streaks says the usual mechanics stop working after about a year. — [REVIEW, maker's claim] [Indie Hackers](https://www.indiehackers.com/post/confession-ive-been-obsessed-with-habits-for-10-years-here-s-why-i-built-another-habit-app-g2XKn5HBiuKW8tP9VBkr)
- Retiring works too: a Streaks customer built two habits firmly enough to remove them and free the slots. — [REVIEW, chosen by the vendor] [Streaks](https://streaks.app/)

### Inferences
- Structure users must maintain (tags, areas, Someday) decays. Structure that maintains itself (dates, rollover, review due dates) survives.
- Prefer a soft hint above about six active habits; never a lock.

### Gaps
- No app publishes usage or retention per feature, so "keep" and "abandon" cannot be measured.

---

## 7. The 20 best mechanisms to borrow

"Fit" and "Effort" are my judgement. Sources are in the sections above.

| # | Mechanism | App | Exact rule | Why it fits a no-punishment, single-user app | Effort | Known downside |
|---|---|---|---|---|---|---|
| 1 | Habit strength score | Loop | `score = prev × m + today × (1−m)`, `m = 0.5^(√freq/13)` | One miss costs about 4–5 points, never everything; works offline | Small | A raw % misleads for rare habits |
| 2 | Skipped on purpose | Loop, Streaks | Third state per day; score and streak unchanged | Honest record of illness or travel | Small | Can hide avoidance |
| 3 | Target per week or month | Streaks, HabitKit | N times per period; streak counts periods | No daily failure | Small | Week start must be clear |
| 4 | "Did you do this yesterday?" | Streaks | Optional prompt; any past day editable | Forgetting to tick is not failing | Small | Nagging if shown every day |
| 5 | Archive with neutral gap | Streaks | History kept; days away count as skipped on restore | Coming back is free | Small | Archived habits are forgotten |
| 6 | Habit sentence | Atoms | "I will X, when Y, so I become Z" | Cue and identity are the core of the method | Small | Resented when compulsory; require only X |
| 7 | Habit stack | Atoms | Ordered chain of existing habits | Gives a cue without a clock | Medium | Broke with several-times-a-day habits; advance after one repetition |
| 8 | Easier-goal suggestion | Streaks | If often missed, offer a smaller goal; accept or ignore | Shrinks the habit instead of blaming the person | Medium | Streaks publishes no threshold; choose one |
| 9 | Habit shown in the task list, never overdue | Marvin | Missed habit jumps to its next day | Late habits cannot pile up | Small | A quietly missed habit goes unnoticed |
| 10 | Limit or quit habit | Loop, Streaks | Day starts complete; full credit up to the limit, then falls to 0 at double | Slips are partial | Medium | Wording trap: ask "allowed up to 3" |
| 11 | Start date and deadline | Things, Todoist | Hidden until start; deadline shown separately | Fewer false due dates, so less false lateness | Medium | Two dates confuse beginners; deadline optional |
| 12 | Automatic shelf for stale tasks | Sunsama | After more than 4 rollovers in a row, leaves Today; 1–14 days or off; work on it keeps it | Today cleans itself without judgement | Medium | A real obligation may vanish; exempt tasks with deadlines, show a notice |
| 13 | Postpone counter, shown only in planning | TickTick | Groups: moved over 2, 3, 5 times | Finds stuck tasks without red marks | Small | Can feel like a tally; ask "split, shrink or drop?" |
| 14 | Fresh day with suggestions | Microsoft To Do | Day list empties nightly; leftovers offered next morning | No wall of old work | Medium | Some hate rebuilding; add "bring all back" |
| 15 | One-by-one planning | TickTick | Step through late and today's tasks: move, finish, delete | About a minute; one decision at a time | Medium | Tedious over about 15 items; allow "the rest later" |
| 16 | Day total with "+" | Marvin, Sunsama | Sum of estimates; "+" if some are missing; "What can wait?" | Effort levels already give the numbers | Small | Four coarse levels: say "about" |
| 17 | Review interval per folder | OmniFocus | Weekly default; first due 7 days after creation | Spreads review into small pieces | Medium | Weekly is too often for quiet folders; offer 2 or 4 weeks, hide future-dated tasks |
| 18 | Sequential list | OmniFocus | Only the first unfinished item is active; off by default | Shows one next action | Medium | Hides parallel work; optional per task or folder |
| 19 | "Won't do" | TickTick, Things | Leaves active lists, kept in history, can be restarted | Letting go is a decision, not a failure | Small | Needs its own look beside Done; no XP |
| 20 | "Help me start" and random pick | Marvin | Button on delayed tasks: what is in the way, one small step, short timer; or draw one from Today | Helps at the hard moment; matches the two-minute idea | Medium | Fun wears off; keep it optional |

**Avoid** (inference from the evidence above): a hard cap on habits; compulsory identity or time fields; repeating tasks that stack copies; red marks only completion can clear; a weekly review that shows everything; automatic calendar placement.
