# How people really manage personal tasks, where lists fail, and which planning routines help

Same tags and grades as `Gamification và ghi nhớ thành quả/2_habit_time_management.md`: **[FT]** full text opened, **[AB]** abstract, record or search extract only, **[SEC]** figure from a secondary source. **Strong / Moderate / Weak** as defined there. "Inferences" are the researcher's own, not findings. Uhlig 2023, Sarrafzadeh 2019, Knouse & Safren 2010, Any.do and the 2025 remote-worker study were read through an extraction tool, not line by line. Topics in the older file are only pointed to.

## 1. What do people record, where, how many tasks are open, and how long do they sit?

### Takeaway
People keep dozens of open tasks in about ten places, write them very briefly, and leave out what they will remember anyway. Tasks get done within days or mostly not at all. (Moderate: small field studies, but two log studies agree on the "fast or never" shape.)

### Cited Findings
- Snapshot of 8 office workers: on average 74.4 active to-dos in 11.25 places; email held most (26.6). Only 14% were in a list. Entries were minimal cues that work only while memory is fresh. [FT] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- Tracking of 7 busy professionals over about a month, 287 task entries: 68% done within a week, 81% dealt with by the end, only 3% dropped without a good reason. Older tasks were no more likely to be finished than newer ones, so the authors infer that what is not done in about two weeks probably never will be. They warn 81% may be too high, because participants chose the tasks. [FT] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- In the same study, done within a week: urgent 93% versus not urgent 44%; important 81% versus 42%; someone expecting it 77% versus 53%. Having a deadline was not significant. Tasks with no written reminder were done more often (88%), partly because routine tasks are not written down. [FT] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- Survey of 178 people: 35% rely on memory for most tasks; 50% are satisfied with their system. A common complaint: the system fails in stressful periods. [FT] — [Haraty et al. 2016](https://www.cs.ubc.ca/labs/edapt/papers/haraty2016_2.pdf)
- Interviews with 16 university staff: 75% still used paper diaries. A 1-to-5 priority field was not valued, because the real question is which item comes next. [FT] — [Blandford & Green 2001](https://agents.media.mit.edu/internal/uropFiles/spring2004/socialNetwork/New%20Effort/Literature%20search/Group%20and%20Individual%20Time%20Management%20Tool%20WYGNWYN.pdf)

### Inferences
- A personal app competes with memory, email and paper, so it should accept a three-word entry and not aim to hold everything.
- "Two weeks untouched" is a fair first guess for when a task has gone cold, resting on one small and one new-user sample.

### Gaps
- Not used: Kamsin, Blandford & Cox 2012 (could not be opened), Gwizdka (not searched), and Leshed & Sengers 2011 (abstract only; it links planning tools to how people live with busyness).
- No count of open tasks per person from a modern app was found.

**Design implication:** Keep quick add to one line and Enter with nothing required, accept cryptic entries, and treat two weeks without activity as the moment to ask a gentle question.

## 2. How many tasks get finished, and can "41% of to-do items are never completed" be trusted?

### Takeaway
The 41% figure is a real company statistic with no method that could be found, so do not quote it as a general fact. Its size is plausible: in the best open log study, half of tasks were not completed within six weeks. (Weak to Moderate; no two sources measure the same thing.)

### Cited Findings

**Tracing the 41% claim**
- It comes from iDoneThis user data: 41% never done; half of the completed items done within a day, 10% within a minute. The founders told WIRED the 41% was for 2014. [FT of the article, forum-hosted copy] — [WIRED](https://discourse.omnigroup.com/uploads/short-url/5mGOH1fZUJlj4t3WiHFBPeN0aRx.pdf)
- The company blog adds that 18% were done within an hour and only 15% of reported "dones" began as to-do items. The posts now redirect to an unrelated site, so only search extracts were seen. No sample size, observation window or definition of "never" was found, and the company sold a done-list product. [AB] — [I Done This blog](https://blog.idonethis.com/?p=305)

**Better data**
- Planner app logs, 24,265 tasks, 957 new users, six weeks: 49.5% completed, 32.0% abandoned, 18.5% still open. Only 26.4% went straight from creation to completion. Completed tasks took a median of half a day. Abandonment had levelled off by day 10. 77.6% of timed tasks were ticked later than planned, typically by about an hour. Preprint; three of six authors work for the app. [FT] — [Halder et al. 2026](https://arxiv.org/pdf/2609.15904)
- In the same data, tasks with a clock time were abandoned less than all-day tasks (31.5% versus 61.8%), but only 416 tasks were all-day. Abandoned tasks had longer estimates (median 45 versus 30 minutes). Subtasks did not go with more completion (45.8% versus 49.6%). Associations only. [FT] — [Halder et al. 2026](https://arxiv.org/pdf/2609.15904)
- Any.do, January to early December 2026: 49.5 million items added, 39.9 million checked off, groceries and subtasks included. More than 69,000 completed tasks had been overdue for over a year. Company blog; not a completion rate. [FT] — [Any.do](https://www.any.do/blog/anydo-2026-wrapped/)
- 29 engineers, 878 planned tasks: priority, urgency and, oddly, lower importance went with same-day completion. Planning, workload and job autonomy did not. [AB] — [Claessens et al. 2010](https://dare.uva.nl/id/f4ffec23-646a-448d-b41c-461ce1dc5e5e)

### Inferences
- Unfinished is not failed: in section 1 most undone tasks had a good reason. Completion rate is a poor score to show a user.
- Some items are written and ticked within a minute: normal logging, but any points system must expect it.

### Gaps
- No official completion rates from Todoist, Wunderlist or Microsoft To Do were found.

**Design implication:** Never show a completion percentage, give "no longer needed" the same dignity as "done", and keep dropped tasks out of the achievement archive.

## 3. Why do lists go stale?

### Takeaway
Four causes recur: entries too vague to act on, projects disguised as tasks, dates that mean nothing, and a list nobody looks at. A ready-made first step has experimental support; merely asking people to plan does not. (Action steps: Moderate. The rest: Weak to Moderate.)

### Cited Findings
- 280 people listed 20 tasks each. After one week, those given action steps written by others finished 47.1%, those asked by email to write their own 40.0%, and controls 37.8%; the last two did not differ. The gain was largest for high-level tasks (44.3% versus 29.7%) and lingering ones (40.6% versus 30.5%). Completion was self-reported. [FT] — [Kokkalis et al. 2013](https://hci.stanford.edu/publications/2013/TaskGenies/TaskGenies-ToCHI2013.pdf)
- Two follow-ups agree: 55.5% versus 49.9% with steps from other users, and 56.2% versus 43.1% with recycled steps (39 people). [FT] — [Kokkalis et al. 2013](https://hci.stanford.edu/publications/2013/TaskGenies/TaskGenies-ToCHI2013.pdf)
- Among academics, failed day plans came mostly from vague task definitions and hidden sub-steps rather than outside interruptions. [FT] — [Ahmetoglu thesis](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf)
- Missed self-imposed deadlines: people who missed one took longer to finish than people who set none, while those who met theirs were faster. [SEC] — [Soman & Cheema 2004, cited in the Wilcox et al. working paper](https://business.columbia.edu/sites/default/files-efs/pubfiles/5892/Procrastination%20and%20Being%20Busy%20-%20Final.pdf)
- Of 304 reported changes to personal systems, the top unmet needs were remembering (55), easy access (37), less upkeep (21) and a better view (17). [FT] — [Haraty & McGrenere 2015](https://graphicsinterface.org/wp-content/uploads/gi2015-19.pdf)
- Two-week diary, 18 people: apps and paper did not differ in self-rated productivity, but paper users missed reminders. One wrote: "I did not keep looking at the list so I forgot." [FT] — [Remote workers study 2025](https://arxiv.org/html/2510.06816v1)

### Inferences
- Demanding detail at capture breaks capture; never adding it breaks execution. The fix is timing: ask for the first step when a task is picked for today or has sat for a while.
- An empty box labelled "next step?" may do little, because prompting alone failed. A suggested step the user edits is closer to what worked. Whether AI-written steps work as well as human ones was not checked.
- An invented date creates a miss that did not need to exist.

### Gaps
- No controlled study of undated versus falsely dated tasks was found.

**Design implication:** Leave new tasks undated by default and never nag for a date; offer an editable first step on tasks of an hour or more, or tasks that have sat for two weeks.

## 4. Daily planning: how long, when, and what about interrupted days?

### Takeaway
On days people plan, they report more engagement and better performance, but list-and-schedule planning helps less when interruptions are heavy. About a third of planned work goes undone. Nothing shows that evening beats morning. (Moderate for engagement, self-reported; Weak for timing and length.)

### Cited Findings
- 187 employees, 1,465 daily records over ten workdays. Time-management planning (list, prioritise, schedule) went with higher engagement (b = .20), and so did contingent planning (expect interruptions, keep slack; b = .08). Engagement went with performance (.53). All self-reported, no causal claim. [FT] — [Parke et al. 2018](https://lbsresearch.london.edu/id/eprint/894/1/Parke%20et%20al.%20(JAP).pdf)
- The benefit of ordinary planning halved between calm and interrupted days (.27 versus .13) and was not significant on the most interrupted days. Contingent planning worked about equally on all days. The prediction that it helps *more* on interrupted days was **not** supported. [FT] — [Parke et al. 2018](https://lbsresearch.london.edu/id/eprint/894/1/Parke%20et%20al.%20(JAP).pdf)
- One-day diary, 20 academics: 34% of planned work (by time) was unfinished, while only 15.6% of the day went on unplanned work. [FT] — [Ahmetoglu thesis](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf). An earlier three-week diary found 27% unfinished. [SEC] — [same thesis, citing Claessens et al.](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf)
- 19 graduate students: 10 write a daily list, 6 make a schedule, 3 make no conscious plan. Asked to do full planning for five days, only 2 of 17 did all of it every day. Some said timed plans caused guilt or anxiety when missed. People skipped planning on chaotic days and on fully predictable ones. [FT] — [Lund & Wiese 2021](https://par.nsf.gov/servlets/purl/10311353)
- Timing, evening: 112 employees over two weeks; planning tomorrow in the evening was unrelated to next-morning wellbeing, while evening worry went with more exhaustion. [AB] — [Casper & Sonnentag](https://core.ac.uk/download/227533835.pdf)
- Timing, morning: mentally reconnecting with work before starting went with more engagement, 151 people, correlational. [AB] — [Sonnentag et al. 2019, press release](https://www.eurekalert.org/pub_releases/2019-03/psu-rtw031519.php)

### Inferences
- Treat the day plan as a short choice, not a timetable: scheduling and estimating are where dropout and guilt appear.
- If a third of planned work goes undone, plan to about two thirds of the available time. This margin is derived, not tested.

### Gaps
- No experiment comparing evening with morning planning, or testing an ideal number of minutes or tasks, was found.
- The evidence comes from employees and academics, not private life.

**Design implication:** Make the plan a one-minute pick for Today, available morning or evening, with Effort adding up quietly to a soft "that is a full day" hint and slack left on purpose; no hourly schedule required.

## 5. Weekly planning: what exactly was tested, and what changed?

### Takeaway
One field study shows that about eight minutes of structured planning on Monday goes with fewer unfinished tasks and less rumination that week, but not more engagement. With no control group, it is promising, not proven. (Weak to Moderate.)

### Cited Findings
- 208 employees, 947 weekly entries: two weeks without the exercise, then five with it, each person compared with themselves. What they did online on Monday, median 7.9 minutes: (1) name three weekly goals, rank them and sharpen the top one; (2) list its steps with cue, deadline, people and place; (3) write an if-then answer to a likely obstacle for each step; (4) picture the obstacle and the response. Outcomes were rated on Friday. [FT] — [Uhlig et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10952538/)
- Weekly results: unfinished tasks −.29 (95% CI −.51 to −.06), rumination −.25 (−.46 to −.03), cognitive flexibility +.19 (.05 to .33), engagement +.05 (−.11 to .20, no effect). Planning for obstacles carried the effect on unfinished tasks. Rumination was falling over time anyway, which weakens that result. [FT] — [Uhlig et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10952538/)
- Counter-evidence: over 9,000 students at three colleges were randomised to a one-off online exercise that built a weekly schedule. No effect on credits, grades or retention; perhaps slightly more study time. [AB] — [Oreopoulos et al.](https://www.nber.org/papers/w25036)
- Goals about actions beat goals about results: in experiments with nearly 4,000 students, "complete practice exams" goals raised task completion and grades, while grade goals did little. [AB] — [Clark et al.](https://www.nber.org/papers/w23638)
- Academics who plan weekly said it gives direction and flexibility, but it broke down when work became varied and busy. [FT] — [Ahmetoglu thesis](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf)

### Inferences
- The two larger results fit together: a *repeated* weekly check may help; a one-off schedule does not.
- The active part seems to be one named priority plus "what might get in the way?", not reorganising the whole list.

### Gaps
- No randomised follow-up to Uhlig et al., and no test of a "weekly review" as taught in popular systems, was found.

**Design implication:** Offer a weekly step of under ten minutes: pick up to three outcomes, name one obstacle and its answer for the top one, clear the cold tasks, finish.

## 6. Does reflecting at the end of a day or week help?

### Takeaway
Short positive reflection may lower stress, and reflecting helps people restart planning after it collapses. The best-known performance claim has a co-author who lost her post over data misconduct. (Weak; people stop quickly.)

### Cited Findings
- Three-week field study with an intervention: a brief end-of-workday positive reflection went with lower stress and better health that evening. [AB] — [Bono et al. 2013](https://digitalcommons.usf.edu/psy_facpub/1911)
- Ten experiments, 4,340 people: reflecting can beat more practice, mainly early in learning. [AB] — [Di Stefano, Gino, Pisano & Staats](https://iris.unibocconi.it/handle/11565/4073466). **Integrity note:** Harvard's inquiry concluded that Francesca Gino manipulated data in at least four studies and revoked her tenure in May 2025; she denies wrongdoing. [AB] — [NBC News](https://www.nbcnews.com/news/us-news/know-harvard-professor-francesca-gino-tenure-revoked-data-fraud-invest-rcna209219). No finding about this specific paper was located, but it should not carry a decision alone. The popular "23% better" version was not verified.
- 15 academics interviewed weekly in lockdown: many dropped planning when life became unpredictable, and regular reflection was a main route back. [FT] — [Ahmetoglu thesis](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf)
- Dropout: see the older file, section 8. Daily diary users fell from 61.7% to 49.7% within two weeks.

### Inferences
- Weekly is a safer default than daily, because daily writing decays fast.
- The app can fill in the "what went well" part from completed tasks, leaving one optional sentence for the user.

### Gaps
- No study comparing daily with weekly reflection, or testing reflection inside a personal to-do app, was found.

**Design implication:** Put reflection inside the weekly step, pre-filled with finished tasks, with one optional line to write; skipping it leaves no trace.

## 7. Choosing from a long list: does showing fewer tasks help?

### Takeaway
A short Today list is sensible but not directly proven. The closest experiment shows that detailed planning helps with one goal but not with six. Choice-overload research says length hurts only under certain conditions. (Weak.)

### Cited Findings
- People got one or six activities to do over five days, and half planned how, when and where. Planning helped those with one, not those with six, apparently by making the difficulty visible. Presenting the set as manageable reduced the problem. [AB, press release] — [Dalton & Spiller 2012](https://www.eurekalert.org/news-releases/749027)
- Choice overload in shopping-type studies: one meta-analysis (63 conditions, N = 5,036) found an average effect near zero with wide variation. [AB] — [Scheibehenne et al. 2010](https://abcwest.cogs.indiana.edu/pmwiki/pdf/scheibehenne.options.2010.pdf). A later one (99 observations, N = 7,202) found it appears when options are complex, the decision is hard or preferences are unclear. [AB] — [Chernev et al. 2015](https://www.kellogg.northwestern.edu/faculty/research/detail/2015/when-product-assortment-leads-to-choice-overload-a-conceptual)
- Against the simple story: in 586,808 completed tasks, having more other open tasks did not slow a task down (hazard ratio about 1.01). [FT, working paper] — [Wilcox et al.](https://business.columbia.edu/sites/default/files-efs/pubfiles/5892/Procrastination%20and%20Being%20Busy%20-%20Final.pdf)
- One interviewed academic found a daily list doable and one long monthly list overwhelming. [FT] — [Ahmetoglu thesis](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf). Yet three of seven professionals kept everything visible on one page. [FT] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)

### Inferences
- Two views answer both needs: a short chosen list for doing and a complete one for reassurance.

### Gaps
- No experiment varying to-do list length, or hiding future tasks, was found. "Three tasks a day" is advice, not a finding.

**Design implication:** Let Today show a small chosen set first with the rest folded under a neutral "more", keep the full list one tap away, and ask detailed when-and-where questions about one task only.

## 8. Rescheduling and rollover: what does repeated postponement do?

### Takeaway
Moved tasks take about twice as long to finish, and feeling bad about a missed date may be part of why. But a moved task is still alive; silence is the clearer sign of abandonment. (Moderate for the slowdown, correlational; Weak for the emotion link.)

### Cited Findings
- To-do app data, 586,808 tasks with deadlines, 28,806 users, 2010 to 2011: each extra push-back went with about 16% lower chance of completion at any moment. Mean time to finish was 12.2 days with no push-back versus 25.5 with at least one, among users with other open tasks (19.4 versus 37.6 among those with none). Completed tasks only. [FT, working paper] — [Wilcox et al.](https://business.columbia.edu/sites/default/files-efs/pubfiles/5892/Procrastination%20and%20Being%20Busy%20-%20Final.pdf); published version confirmed [AB] — [Wilcox et al. 2016](https://econbiz.de/Record/how-being-busy-can-increase-motivation-and-reduce-task-completion-time-wilcox-keith/10012164861)
- In a scenario experiment (97 people), missing a deadline raised negative feelings and the wish to put the task off, less so for busy people. [FT, working paper] — [Wilcox et al.](https://business.columbia.edu/sites/default/files-efs/pubfiles/5892/Procrastination%20and%20Being%20Busy%20-%20Final.pdf)
- **Conflict:** in the 2026 logs each extra reschedule went with slightly *higher* odds of completion (OR 1.007). The authors call this survivorship: a task still being moved has not been given up. Automatic roll-forward of recurring items inflates the counts. 58.4% of tasks were never moved, 38.3% three times or more. [FT] — [Halder et al. 2026](https://arxiv.org/pdf/2609.15904)
- Moving a task to the next day by hand reminded people of it, spurred them, or gave a chance to revise it. Tools where tasks simply persist lose that moment. [FT] — [Lund & Wiese 2021](https://par.nsf.gov/servlets/purl/10311353)
- One academic said her planner stopped working because overfilled days kept rolling on to the next. [FT] — [Ahmetoglu thesis](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf)
- Postponing is ordinary: 16% of active email users defer at least one message per weekday, for lack of time, missing information or high effort. [FT] — [Sarrafzadeh et al. 2019](https://ar5iv.labs.arxiv.org/html/1901.04375). Any.do users snoozed 30.3 million reminders in 2026, most often by one hour. [FT] — [Any.do](https://www.any.do/blog/anydo-2026-wrapped/)

### Inferences
- The two log studies measure different things (speed of completed tasks; odds across all tasks). Both fit "often-moved tasks are slow and need help".
- Silent rollover removes a useful decision; red overdue labels may add the bad feeling. A middle way: carry tasks over without comment, then ask once.

### Gaps
- No study was found that compares overdue labels, silent rollover and manual moves. Claims that overdue counters make people quit are opinion only.

**Design implication:** Keep late tasks in Today with neutral wording and no count of lateness; after about three moves offer four equal choices: do 15 minutes, make it smaller, set aside without a date, let it go.

## 9. Remembering one-off tasks: which reminders work?

### Takeaway
Getting a cue at the right moment works far better than memory. Time reminders are what people mostly use for one-off tasks, cues that stand out work better, and a few batches a day beat a stream. (Reminders: Strong in the lab, Weak to Moderate in life. Batching: one trial.)

### Cited Findings
- Review: diary studies suggest 50 to 70% of everyday memory failures are forgotten intentions. In lab tasks memory alone gives about 50 to 60% accuracy, reminders 90 to 100%. People tend to set more reminders than they need. [FT] — [Gilbert et al. 2022](https://discovery.ucl.ac.uk/id/eprint/10151884/1/Gilbert2022_Article_OutsourcingMemoryToExternalToo.pdf)
- 576,080 spoken time reminders from 92,264 users: about 25% were for within the hour and 80% within 24 hours, most often created later in the day. Errands, chores and contacting people led. Place- and person-based reminders were less common. [FT] — [Graus et al. 2016](https://www.erichorvitz.com/Cortana-reminders_UM_2016.pdf)
- Event versus time: in a realistic virtual-reality test, the length of the delay mattered, not the type of task. [AB] — [Event- and time-based memory study 2021](https://arxiv.org/abs/2102.10448)
- A cue you will meet at the right place helps if it stands out: coupon use was 24% with an odd visual cue versus 17% without. [SEC] — [Wharton on Rogers & Milkman 2016](https://knowledge.wharton.upenn.edu/article/stop-tracks-hack-forgetfulness/)
- Location reminders proved useful in a month-long field study, but a simple radius around a place was not enough. [AB] — [Ludford et al. 2006](https://vcp.isr.uci.edu/content/because-i-carry-my-cell-phone-anyway-functional-location-based-reminder-applications.html)
- 237 phone users, two weeks: notifications batched three times a day gave less inattention (d = −0.65), more felt productivity (d = 0.57) and better mood; hourly batches did little; switching all off raised anxiety (d = 0.56). Another 108 people did not complete the study and were left out. [FT] — [Fitz et al. 2019](https://static1.squarespace.com/static/57a40c19414fb54f51f8095f/t/614a55faa7b89e25f4e48ad1/1632261627146/2019+Fitz+Batching.pdf)

### Inferences
- A list without alerts needs an existing moment that opens it, such as computer start-up, a phone widget or a morning digest.

### Gaps
- No field comparison of time, place and event reminders for the same tasks was found.

**Design implication:** Alert at a clock time only when the user asks for one, bundle everything else into one morning and one optional evening digest, and offer "15 minutes / 1 hour / this evening / tomorrow" as snooze choices.

## 10. Does one method suit everyone?

### Takeaway
No. People differ from each other and from themselves as workload changes, and rigid methods are dropped. Structured planning training does help adults with ADHD, but with a therapist, not an app. (Moderate.)

### Cited Findings
- Three tendencies, not fixed types: adopters use a dedicated app (46% of 164), make-doers use whatever is at hand (28%), DIYers shape general tools (19%). Over half of adopters simply used what was pre-installed. [FT] — [Haraty et al. 2016](https://www.cs.ubc.ca/labs/edapt/papers/haraty2016_2.pdf)
- Changes over time: 53% of 304 reported changes meant switching or adding tools. Causes included unmet needs (74%) and busier or changed lives (95 of 304). [FT] — [Haraty & McGrenere 2015](https://graphicsinterface.org/wp-content/uploads/gi2015-19.pdf)
- Many people plan in more detail as load rises. [FT] — [Lund & Wiese 2021](https://par.nsf.gov/servlets/purl/10311353). In extreme periods some stop, then return later. [FT] — [Ahmetoglu thesis](https://discovery.ucl.ac.uk/10217723/9/Ahmetoglu_10217723_Thesis_sig_removed.pdf)
- ADHD: therapy that begins with one calendar, one task list, prioritising and splitting tasks: 56% responded versus 13% on medication alone (31 adults). Group training in planning beat supportive therapy (45 versus 43 people). Small, short trials. [FT of a review] — [Knouse & Safren 2010](https://pmc.ncbi.nlm.nih.gov/articles/PMC2909688/)
- None of the moderators tested in the weekly planning study was significant. [FT] — [Uhlig et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10952538/). The older file (section 6) reports that added planning exercises hurt people who already plan a lot.

### Inferences
- For one user, "personalised" means the depth of planning can change by week. In a bad week, capture plus Today has to be enough.

### Gaps
- No study matches planning methods to people by a measured preference for planning.

**Design implication:** Make every planning layer optional and separately removable, so the app degrades to "Inbox plus Today" in a hard week and welcomes the user back without a backlog screen.

## 11. Tasks and habits: can planning become a routine, and when is recurring work a habit?

### Takeaway
No study was found that measures whether daily planning or a weekly review becomes automatic. Frequent, simple, same-context actions suit habit treatment; rare or variable ones suit a scheduled task. (Weak; largely inferred.)

### Cited Findings
- Everyone tracked began the day with email or voicemail, and routine tasks were rarely written down because they are remembered as habits. [FT] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- 111 new gym members over 12 weeks: about four sessions a week for six weeks was the minimum for an exercise habit. Consistency and low complexity predicted it. One observational study. [AB] — [Kaushal & Rhodes 2015](https://pubmed.ncbi.nlm.nih.gov/25851609/)
- 69.2% of new planner users were "passive": they set up recurring items, then came back only sporadically. [FT] — [Halder et al. 2026](https://arxiv.org/pdf/2609.15904)

### Inferences
- Working rule: treat as a **habit** if it happens about four or more times a week, in the same context, takes one simple action and has no harmful deadline. Treat as a **recurring task** if it is weekly or rarer, varies each time, or has a consequence when missed (bills, reports).
- By this rule a weekly review is a recurring task with its reminder kept on; a daily one-minute pick can be a habit.
- Recurring tasks should not pile up: one open copy, which moves on when done.

### Gaps
- The four-times threshold comes from exercise only. Transfer to chores or planning is assumed.

**Design implication:** Let users tie the daily pick to an existing moment (first app open, after coffee), make the weekly step a dated recurring task, and suggest "habit or repeating task?" from frequency when something repeats.

## 12. The most common ways a personal task list fails

| # | Failure | Evidence | Counter-measure |
|---|---|---|---|
| 1 | **Tasks live outside the list** (head, email, paper) | Only 14% of to-dos were in lists; 35% rely on memory (s.1). Moderate | One-line capture everywhere, nothing required |
| 2 | **Vague entries go dead** once the memory fades | Field observation (s.1), sources of failed plans (s.3). Weak to Moderate | Ask for a first step when picked, not when captured |
| 3 | **Projects posing as tasks** | High-level tasks: 44.3% done with given steps versus 29.7% without (s.3). Moderate | Offer an editable first step on big tasks |
| 4 | **Nobody looks at the list** | "Remembering" is the top reason people change systems; paper users forgot to look (s.3). Moderate | Tie Today to an existing moment; one morning digest |
| 5 | **The day is overfilled** | 27 to 34% of planned work left undone (s.4). Moderate | Sum Effort softly, plan to about two thirds, leave slack |
| 6 | **Old tasks silently rot** | Abandonment levels off by day 10; little is finished after two weeks (s.1, 2). Moderate | Ask once, then "set aside" or "let go" without blame |
| 7 | **Fake dates and repeated moving** | Twice the time to finish after a push-back; missed self-set deadlines slow people (s.3, 8). Moderate, correlational | Undated by default; help after about three moves |
| 8 | **Guilt turns into avoidance** | Missed deadline raises bad feelings and delay (s.8); timed plans caused guilt (s.4). Weak to Moderate | No red, no lateness count, neutral words |
| 9 | **Too much planning at once** | Planning helped one goal, not six; 2 of 17 kept a full routine for five days (s.4, 7). Weak to Moderate | One detailed plan at most; minute-long daily pick |
| 10 | **The system collapses in busy weeks** | Common complaint in survey and interviews (s.1, 6, 10). Moderate, self-report | Works at zero planning; clean return with no backlog screen |

**What to avoid claiming:** "41% of to-dos are never done", "plan in the evening, not the morning", "three tasks a day is optimal", "weekly reviews are proven", and "overdue labels make people quit". The sources above do not support any of these.
