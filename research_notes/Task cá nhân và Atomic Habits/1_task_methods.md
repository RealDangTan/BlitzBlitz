# Personal task management methods: what each building block prescribes and how well it is supported

For one person managing their own work. "Earlier notes" means the existing file on habits and time management; its topics are not repeated here.

Verification tags: **[FT]** = full text or full page opened (sometimes read through an extraction tool). **[AB]** = only the abstract, record, press release or search extract seen. **[SEC]** = figure taken from a secondary source.

Evidence grades: **Strong** = several randomised studies or a consistent meta-analysis. **Moderate** = a few good studies, or a meta-analysis with bias problems. **Weak** = small, single, uncontrolled or self-report. **Untested** = no direct test found. "Design implication" and "Inferences" lines are the researcher's reasoning.

**Correction that affects anything written before September 2026:** Ariely & Wertenbroch (2002), the standard citation for self-imposed deadlines, was retracted on 2 September 2026. See section 6.

## 1. Getting Things Done (GTD): what does it require, and has it been tested?

### Takeaway
No controlled trial of GTD as a whole was found; support is a theoretical paper plus a vendor survey. Writing things down and naming a concrete next step have indirect support, short weekly planning has one field experiment, and the two-minute rule and contexts are untested. The weekly review is among the steps its own publisher says people resist most.

### Cited Findings

**GTD as a system (Weak)**
- Five steps: capture, clarify, organise, reflect (review), engage. [FT, David Allen Company handout] — [University of Glasgow copy](https://www.gla.ac.uk/media/Media_712721_smxx.pdf)
- Heylighen & Vidal (2008) is a theoretical argument that the brain leans on the environment as memory. They found no academic study of GTD as of 2007 and call direct testing hard. [AB] — [preprint](https://web-archive.southampton.ac.uk/cogprints.org/6289/1/Heylighen-Vidal-GTD-Science.pdf)
- Vendor survey of 2,072 managers and employees: GTD-type habits went with higher performance and lower stress (R = .79 and .78). Self-reported, cross-sectional, from the company that sells GTD training. [FT] — [Crucial Learning](https://cruciallearning.com/blog/how-to-manage-it-all/)
- Field study (19 interviews, 178 surveyed): three users had tried GTD-based tools, one kept using one. Others borrowed pieces; one called it too much overhead. A common complaint: personal systems fail in stressful periods. [FT] — [Haraty et al. 2016](https://www.cs.ubc.ca/labs/edapt/papers/haraty2016_2.pdf)
- **Design implication:** borrow parts, do not build "GTD mode"; the system must still work when the user ignores it for a bad week.

**Capture 100% of what has your attention, outside your head (Moderate, indirect; recording is covered in earlier notes)**
- Seven professionals, 287 tasks followed for about a month: lists held the more important tasks that were being delayed. By the end, the type of reminder made almost no difference to completion. [FT, very small sample] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- **Design implication:** make Inbox capture one line and one key, with no required fields.

**Clarify into a next action, with a separate projects list (Moderate for concreteness, see section 7; the projects list is untested)**
- Decide the very next action; if the outcome takes several steps, also record a project. [FT] — [handout](https://www.gla.ac.uk/media/Media_712721_smxx.pdf)
- **Design implication:** a task with sub-tasks is already a "project"; show its next open sub-task on Today instead of adding a separate Project object.

**Two-minute rule (Untested)**
- If the next action takes under two minutes, do it now; otherwise delegate or defer. [FT] — [handout](https://www.gla.ac.uk/media/Media_712721_smxx.pdf)
- No test of the rule or the threshold was found. Starting with small tasks tends to continue into more small tasks (section 3).
- **Design implication:** keep it for the moment of processing the Inbox only; do not add a 2-minute Effort level or a "quick wins" list on Today.

**Contexts: calls, errands, emails (Untested)**
- Sort next actions into categories if useful. [FT] — [handout](https://www.gla.ac.uk/media/Media_712721_smxx.pdf)
- Nearest evidence, 2.4 million radiology readings: grouping similar cases by one's own choice slowed doctors down, while grouping imposed from outside helped. [AB] — [Ibanez et al. 2018](https://ideas.repec.org/a/inm/ormnsc/v64y2018i9p4389-4407.html)
- **Design implication:** optional tags at most; folders and sections already cover the need.

**Waiting-for and Someday/Maybe (Untested directly; Someday has indirect support in section 5)**
- The official weekly checklist has the user review projects, waiting-for and someday/maybe items as separate lists. [AB] — [GTD Weekly Review PDF](https://gettingthingsdone.com/wp-content/uploads/2014/10/2016-GTD-Weekly-Review-.pdf)
- **Design implication:** a Waiting state that hides the task until a chosen date, and one Someday place that never appears in Today or in counts.

**Weekly review (Moderate to weak)**
- Get clear, get current, get creative: empty the inbox, check every list and the calendar, look at someday items. [AB] — [official checklist](https://gettingthingsdone.com/wp-content/uploads/2014/10/Weekly_Review_Checklist.pdf). The publisher calls it the critical success factor and among the steps people resist most. [AB] — [GTD Best Practices: Review](https://gettingthingsdone.com/2011/11/gtd-best-practices-review-part-4-of-5/)
- Closest real test: 208 employees, 947 weekly entries. A Monday form (goals, steps, obstacles, fallback plans; median 7.9 minutes) went with fewer unfinished tasks (−.29, 95% CI −.51 to −.06), less rumination (−.25) and more cognitive flexibility (.19). Work engagement did not change. No separate control group, self-reported, small effects. [FT] — [Uhlig et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10952538/)
- Why it is dropped (practitioner reports, not evidence): long lists, overwhelm, no fixed time, and treating one missed review as total failure. [AB and FT] — [GTD site comments](https://gettingthingsdone.com/2011/11/gtd-best-practices-review-part-4-of-5/), [GTD forum](https://forum.gettingthingsdone.com/threads/why-some-people-struggle-with-gtd.18632/)
- **Design implication:** a guided, skippable weekly session of under 10 minutes that shows only what needs a decision and ends with a plan for next week, never "you missed a review".

### Inferences
- Uhlig et al. tested weekly *planning* with obstacles and fallbacks, not GTD's full list audit. Copy the tested part.
- A full review grows with the list, so it fails when most needed. Surfacing stale items automatically reduces that.

### Gaps
- No survey data on which GTD part is dropped most. A 2014 study of GTD using blog posts exists ([record](https://www.academia.edu/81576116/Getting_Things_Done), [AB]) but could not be opened.

## 2. Limiting work in progress and Personal Kanban: what is the evidence for one person?

### Takeaway
Keeping few things open at once is one of the better-supported ideas here: natural-experiment data on judges, a court scheduling intervention and lab work point the same way. The support is for "few", not for any number, and some overlap can beat none when tasks involve waiting. (Direction: moderate. Any specific number: untested.)

### Cited Findings

**Visualise the work (board) (Untested for one person)**
- Personal Kanban has two rules: visualise your work, and limit work in progress. Start with Options, Doing, Done; add Today, Waiting or Blocked if useful. [FT] — [Personal Kanban](https://personalkanban.com/learn/personal-kanban/)
- **Design implication:** a Doing section is enough; no separate Kanban product mode.

**Limit how many tasks are open (Moderate)**
- About 2 to 3 items in Doing for an individual, adjusted after watching what stalls; nothing new enters until something finishes or is deliberately removed. [FT] — [Personal Kanban](https://personalkanban.com/learn/personal-kanban/)
- Italian judges with randomly assigned, comparable caseloads: those working more trials in parallel took longer to finish the same workload, with no change in the share of decisions appealed. [AB] — [Coviello, Ichino & Persico 2015](https://econpapers.repec.org/RePEc:bla:jeurec:v:13:y:2015:i:5:p:906-947). Estimated size: 1% more juggling, 2% longer case time. [SEC, in Bray et al. below]
- Follow-up intervention: six appeal judges switched to finishing the oldest *case* first, which cut their number of open cases. Over eight years average case duration fell 12%, against 44 comparison judges (assignment not strictly random). The authors still advise keeping *some* cases open, to fill waiting time. [FT] — [Bray et al. 2016](https://www.kellogg.northwestern.edu/faculty/bray/doc/judges/judge.pdf)
- Lab: 218 students did a Sudoku and a word search, same total time. Forced switching every four minutes scored 23 points below doing them in sequence (p = .02; the round-one average was about 190 points). Free switching did almost as badly (−21, p = .06). [FT, working paper] — [Buser & Peter](https://papers.tinbergen.nl/11044.pdf)
- Counter-evidence: emergency physicians were faster with some parallel patients than with none, then slower past a threshold; quality followed the same curve. [AB] — [KC 2014](https://ideas.repec.org/a/inm/ormsom/v16y2014i2p168-183.html)
- Software teams (not individuals): in 8,000+ work items from five teams over four years, fewer open items went with shorter lead time, but no optimal limit could be named. [AB] — [2018 study](https://unpaywall.org/10.1145%2F3239235.3239238)
- **Design implication:** a soft limit of 3 in Doing, adjustable, that asks "finish or pause one?" and never blocks; Waiting items do not count.

**Leave a note when you stop (attention residue) (Moderate to weak)**
- Two experiments: people who leave a task unfinished struggle to let go and do worse on the next one. [AB] — [Leroy 2009](https://ideas.repec.org/a/eee/jobhdp/v109y2009i2p168-181.html)
- Four studies: briefly noting where you stopped and how you will resume reduced the residue and protected performance on the interrupting task. [AB] — [Leroy & Glomb 2018](https://ideas.repec.org/a/inm/ororsc/v29y2018i3p380-397.html). It takes under a minute. [AB, press] — [University of Washington](https://www.washington.edu/news/2018/01/16/task-interrupted-a-plan-for-returning-helps-you-move-on/). No independent replication was found.
- **Design implication:** when a task leaves Doing unfinished, offer one optional line, "Next time, start with…", shown when it is reopened.

**Interruptions (Moderate; popular figure misused)**
- Lab, 48 people: interrupted email work was finished *faster* (20.3 and 20.6 minutes versus 22.8), with no more errors, but stress rose from 6.9 to over 9 on a 20-point scale, with more frustration and effort. [FT] — [Mark, Gudith & Klocke 2008](https://www.ics.uci.edu/~gmark/chi08-mark.pdf)
- "It takes 23 minutes to refocus" is not a result of that paper. In an interview the author gave 23 minutes 15 seconds as the average time before people *returned* to interrupted work, after about two other tasks. [FT] — [Gallup interview](https://news.gallup.com/businessjournal/23146/too-many-interruptions-work.aspx)
- **Design implication:** batch and mute the app's own notifications during a focus session; never quote "23 minutes".

### Inferences
- Part of the gain is plain arithmetic: finishing one thing before starting the next gets the first result out earlier, even with no switching cost. That part applies to anyone.
- These results concern *active* tasks. They do not say a long backlog is harmful if it stays out of sight.

### Gaps
- No trial of Personal Kanban or a WIP limit for individuals was found.

## 3. Prioritising: matrices, short daily lists, hardest first or easiest first?

### Takeaway
No direct test was found for any branded prioritising tool (Eisenhower, Ivy Lee, 1-3-5, ABCDE), and two have doubtful origin stories. What is supported is the problem they target: people drift towards small and urgent-looking tasks. Hardest-first builds confidence without raising output; easiest-first keeps people on easy work.

### Cited Findings

**Eisenhower matrix: urgent and important, four boxes (Untested as a tool)**
- Origin: Eisenhower said a version of the line on 19 August 1954 in Evanston and credited an unnamed former college president. [FT] — [Quote Investigator](https://quoteinvestigator.com/2014/05/09/urgent/). The four-box grid comes from Stephen Covey's 1989 book, not from Eisenhower. [SEC] — [Rework history](https://resources.rework.com/libraries/history-of-productivity/history-of-the-eisenhower-matrix)
- No controlled study of the matrix was found. The bias behind it is real: the mere-urgency effect (earlier notes).
- People already prioritise fairly well: of 287 tasks only 3% were dropped without a good reason; 81% of high-importance tasks were done within a week versus 42% of low. [FT, seven people] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- **Design implication:** no matrix screen; Priority already carries importance and the date carries urgency. Show Priority where the choice is made, on Today.

**Short daily list: Ivy Lee's six, MITs, 1-3-5 (Untested; number arbitrary)**
- Ivy Lee: each evening write at most six tasks for tomorrow, rank them, work on the first until done, carry the rest over. The US$25,000 cheque story is legend: the earliest trace found is from the 1960s. [FT] — [James Clear](https://jamesclear.com/ivy-lee); [Fortune](https://fortune.com/2022/09/01/dark-history-executive-to-do-list-productivity-history-jim-edwards/)
- 1-3-5: one big, three medium, five small tasks a day. [AB] — [Fast Company on The Muse's rule](https://www.fastcompany.com/3007885/1-3-5-rule-more-doable-do-lists)
- Indirect support for few: detailed plans helped with one goal but generally not with several, because it made the load look hard and lowered commitment. Framing the load as manageable helped. [AB] — [Dalton & Spiller 2012](https://ideas.repec.org/a/oup/jconrs/doi10.1086-664500.html)
- **Design implication:** let the user mark up to 3 tasks as today's focus, and show the day's total Effort against a normal day; do not enforce 1-3-5.

**ABCDE (Untested)**
- Grade tasks A to E and finish all A items before any B. [AB] — [publisher chapter page](https://oreilly.com/library/view/eat-that-frog/9781626569430/xhtml/ch06.html)
- **Design implication:** the four Priority levels cover this; skip.

**Eat the frog: hardest first (Moderate for confidence, none shown for output)**
- Six experiments plus one, N = 2,013. People prefer and expect more confidence from easy-to-hard. In practice hard-to-easy gave higher self-efficacy (d = 0.72 in three pooled follow-ups, N = 1,149). It did *not* change later performance (d = 0.05), and for realistic job-application tasks order made no difference to confidence. [FT] — [Habbert & Schroeder 2020](https://julianaschroeder.com/s/Eat-The-Frog-First.pdf)
- The authors note that novel work may be better started easy, and that failing a hard first task could put people off. [FT, same paper]
- **Design implication:** an optional sort, "biggest first", not a rule; for a task the user keeps avoiding, offer a small first step instead.

**Easiest first (Weak, mostly against)**
- Task game, 111 students: told to start with small tasks, people earned 8.8 points; told to start with large ones, 15.2 (d = 0.97). Free to choose, 54% started small, and 65% in a second study of 136. Large tasks were built to pay more, so this shows a bias, not that big is always better. [FT] — [Rusou, Amar & Ayal 2020](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/71EC8D2356D1313AB5E7D788BBEBAA93/S1930297500007518a.pdf/the-psychology-of-task-management-the-smaller-tasks-trap.pdf)
- Radiologists: picking the shortest cases first was the costliest self-chosen order, and choosing itself takes time. [AB] — [Ibanez et al. 2018](https://ideas.repec.org/a/inm/ormnsc/v64y2018i9p4389-4407.html). The emergency-department version is in the earlier notes.
- **Design implication:** never sort Today by shortest first by default, and never let many 15-minute tasks out-earn one half-day task.

**Value versus effort (Moderate to weak: sound arithmetic, indirect lab support)**
- If each task has a value and a duration, doing the highest value-per-time first is provably optimal for total weighted waiting. [SEC] — [IEEE overview](https://technav.ieee.org/topic/single-machine-scheduling/). It assumes both numbers are known and comparable.
- **Design implication:** with Priority and Effort already stored, a quiet "suggested order" is possible; offer it as a sort, with the user's manual order always winning.

### Inferences
- Bellotti's team concluded that the hard part is getting important work done despite surprises, not choosing it. More sorting tools solve the smaller problem.
- Since choosing costs time, an order set once a day beats a list that invites reshuffling.

### Gaps
- No study was found comparing a capped daily list with an uncapped one. No source was opened for "most important tasks" (MITs); it is treated as a variant of the short list.

## 4. Time blocking, timeboxing and Pomodoro: what do controlled studies say?

### Takeaway
No controlled comparison of time blocking with a plain list was found. Three student studies of breaks disagree on mood but agree that fixed Pomodoro intervals do not produce more completed work than self-chosen breaks. Breaks themselves modestly help energy. (Breaks for energy: moderate. Fixed length: mixed. Time blocking: untested directly.)

### Cited Findings

**Time blocking (Untested directly)**
- Company experiment at Atlassian: 59 staff, one week, no control group. Blocked time rose 49%, and about 70% said they made more progress on priorities than usual. Self-reported, vendor-run. [FT] — [Atlassian](https://www.atlassian.com/blog/distributed-work/calendar-redesign-experiment)
- The "53% more tasks" figure on [Wikipedia](https://www.wikipedia.org/wiki/Timeblocking) could not be traced; do not use it. [AB]
- Diary study, 187 employees, 1,465 days: on days with more list-making and prioritising, people were more engaged (.20) and rated themselves more productive. The benefit weakened with interruptions and vanished on the most interrupted 19% of days. Planning for interruptions helped a little (.08) whatever the day was like. Correlational. [FT] — [Parke et al. 2018](https://lbsresearch.london.edu/id/eprint/894/1/Parke%20et%20al.%20(JAP).pdf)
- Side effect: across 13 studies of leisure, fixing a clock time made enjoyable activities feel more like work; a rough window did not. [AB] — [Washington University](https://source.washu.edu/2016/03/scheduling-takes-fun-free-time)
- **Design implication:** support a loose slot (morning, afternoon, evening) before exact hours, and leave part of the day unplanned by default.

**Timeboxing: fixing the time spent (Weak)**
- People dawdle when extra time appears in small lab tasks: replicated in 1999, with one failure to replicate in 1973. [AB] — [Brannon et al. 1999](https://link.springer.com/article/10.3758/BF03210823)
- **Design implication:** treat Effort as an optional time box ("spend 1 hour on this"), where stopping at the end counts as success and offers the resume note.

**Pomodoro (Mixed)**
- 25 minutes of work, 3 to 5 minutes off, 15 to 30 after every four. A session cannot be split; activities over 5 to 7 sessions are broken down, tiny ones combined; the day is capped at the sessions available. [FT] — [Cirillo's booklet](https://internal.ischool.umd.edu/wp-content/uploads/2020/12/ThePomodoroTechnique_v1-3.pdf)
- For: 87 students. Fixed schedules (24/6 or 12/3 minutes) gave better concentration and motivation and less fatigue than self-chosen breaks, with similar task completion in less time. [AB] — [Biwer et al. 2023](https://pubmed.ncbi.nlm.nih.gov/36859717/); details as reported by [Smits et al. 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12292963/)
- Against: 94 students, two hours. With 25/5, fatigue rose faster and motivation fell faster than with self-chosen breaks. Productivity, completion (67 to 70%) and flow did not differ. "Flowtime" (free work length, break scaled to it) was no better. [FT] — [Smits et al. 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12292963/)
- Against: 176 students, 12/3 versus self-chosen. No difference in comprehension or study time; self-chosen breaks gave more energy, concentration and motivation (d = 0.36 to 0.54) and were preferred. [FT] — [Göksu et al. 2026](https://www.mdpi.com/2076-328X/16/7/1158)
- **Design implication:** keep the Pomodoro widget with 25/5 as a starting preset, but allow any length, extending past the bell and an open-ended count-up timer; no penalty for a broken session.

**Short breaks in general (Moderate for energy, not for output)**
- Meta-analysis, 22 samples, N = 2,335, breaks up to 10 minutes: more vigour (d = .36), less fatigue (d = .35), no significant effect on performance (d = .16, p = .12) and none on demanding mental work (d = −.09). Longer breaks helped performance more. Only 4 of 22 studies had low risk of bias. [FT] — [Albulescu et al. 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9432722/)
- **Design implication:** after long or heavy sessions suggest a break longer than 10 minutes, and describe breaks as restoring energy, not boosting output.

### Inferences
- A timer may help most with *starting*, which these studies did not test: participants were already in a study session.

### Gaps
- Every Pomodoro study found used students in a single session. Nothing covers weeks of use or office work.

## 5. Closed lists, someday lists and pruning: is letting go healthy?

### Takeaway
Closed lists have no direct test. Letting go of goals that no longer work goes with less distress, especially when something new replaces them, but this is correlational and about life goals, not to-do items. (Closed lists: untested. Disengagement: moderate, correlational.)

### Cited Findings

**Closed list, "do it tomorrow" (Untested)**
- Forster's closed list takes no new items; new work goes onto tomorrow's list, and unfinished work moves on. [SEC] — [Workflowy guide](https://blog.workflowy.com/do-it-tomorrow/)
- **Design implication:** a gentle version: after the day's plan is set, new tasks go to the Inbox or tomorrow by default, and one tap adds them to Today.

**Dismissal of what you keep skipping (Untested)**
- Autofocus 4: cycle through an old closed list; if a full pass produces no action, mark everything left as dismissed. Later decide for each item: drop it, re-enter it (perhaps reworded), or set a review date, and ask why it was not done. [FT] — [Forster's rules](http://markforster.squarespace.com/blog/2009/9/5/preliminary-instructions-for-autofocus-v-4.html)
- Supporting field data: tasks still open after about two weeks were unlikely ever to be done. [FT, seven people] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- **Design implication:** when an undated task has not been touched for about two to four weeks, or has been moved several times, ask once: smaller, someday, or let go?

**Declaring a backlog, or "bankruptcy" (Untested)**
- Forster advises against catching up when far behind: sweep the old pile aside, start fresh, and clear it separately. [AB] — [Forster's blog](http://markforster.squarespace.com/blog/2008/2/20/getting-going-again.html)
- **Design implication:** a "fresh start" button on return after a gap that moves all overdue tasks to one recoverable place, with neutral words and no deletion.

**Goal disengagement (Moderate, correlational)**
- Meta-analysis of 235 studies and 1,421 effect sizes: letting go of unattainable goals went with lower stress, anxiety and depression; taking up new goals went with wellbeing and life satisfaction. The authors rate the evidence low to moderate, mostly cross-sectional, with likely publication bias. [AB] — [Riddell et al. 2025 repository record](https://eprints.soton.ac.uk/506833/); [press release](https://www.eurekalert.org/news-releases/1106243)
- Earlier meta-analysis by the originators: small to medium effects across 30+ samples. [SEC] — [Haase et al. 2021](https://haaselab.sesp.northwestern.edu/files/2023/05/Haase-et-al.-2021-Mot-Sci.pdf). Disengagement may reduce bad feelings without adding good ones. [SEC] — [Hamm et al. 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9124288)
- **Design implication:** "Let go" is a first-class, neutral outcome beside Done, kept in history, followed by an optional "what instead?".

**Too many goals (Moderate to weak)**
- Goal conflict appears to hurt performance and wellbeing, though comparable research designs are lacking. [AB] — [Gorges & Grund 2017](https://frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2017.02011/full). Dalton & Spiller (section 3) is the experimental counterpart.
- **Design implication:** warn softly on the number of *active* folders or goals, never on the size of the Someday list.

### Inferences
- Applying life-goal disengagement research to "delete old to-dos" is a stretch. The safer argument: stale items make lists long, and long lists are a reported reason reviews fail.

### Gaps
- Correlation sizes from the 2025 meta-analysis could not be opened.
- No experiment on pruning a task list was found.

## 6. Deadlines: do self-imposed or fake due dates help?

### Takeaway
The famous evidence for self-imposed deadlines is gone: the paper was retracted in 2026 after a failed replication and signs of data tampering, and two other studies found interim or hard deadlines harmful. Long deadlines do seem to backfire. Do not invent dates for tasks that have none. (Self-imposed and interim deadlines: not supported. Long deadlines delay action: moderate.)

### Cited Findings

**Self-imposed deadlines (Not supported)**
- Ariely & Wertenbroch (2002) reported that self-set deadlines help and evenly spaced imposed ones help more. *Psychological Science* retracted it on 2 September 2026 at Wertenbroch's request; he said much or all of the data are false, and Ariely said the data cannot be trusted. [FT] — [Retraction Watch](https://retractionwatch.com/2026/09/03/procrastination-study-duke-dan-ariely-psychological-science-data-colada-tampering-retraction/)
- Analysts concluded that data in both of its studies had been altered. [FT] — [Data Colada 138](https://datacolada.org/138), [139](https://datacolada.org/139)
- Preregistered replication, 124 participants: no effect of deadline type on errors found, lateness or pay (F = 0.18, 0.35, 0.22). About 90% of those allowed to set binding deadlines did so, so people *want* them. [FT, 2025 manuscript] — [Hyndman & Bisin](https://bpb-us-e1.wpmucdn.com/wp.nyu.edu/dist/c/16384/files/2025/09/Ariely_Replication-1.pdf)
- 75 hours of study over five weeks: about 40% finished with weekly interim deadlines, over 60% without. [SEC, in Hyndman & Bisin] — [Burger et al. 2011](https://econpapers.repec.org/RePEc:eee:jeborg:v:77:y:2011:i:3:p:393-404). Another experiment by the replication authors also found worse results with hard deadlines. [SEC, same manuscript]
- **Design implication:** never cite the 2002 paper; do not auto-suggest interim due dates or lock a date against change.

**Long deadlines and "plenty of time" (Moderate)**
- Longer deadlines lead people to infer the task is harder, commit more resources, and delay or quit more, even when the length is arbitrary. The effect weakens for well-defined or familiar tasks. [AB] — [Zhu, Bagchi & Hock 2019](https://academic.oup.com/jcr/advance-article/doi/10.1093/jcr/ucy030/4962206); [Johns Hopkins summary](https://hub.jhu.edu/2018/05/31/meeting-deadlines-time-management-behaviors)
- Pleasant things too: café vouchers valid three weeks were used more than those valid two months. [AB] — [Shu & Gneezy 2010](https://econbiz.de/Record/procrastination-of-enjoyable-experiences-shu-suzanne/10008666363)
- Field experiment, 3,276 people asked to complete a five-minute charity survey: 6.6% responded with a one-week deadline, 5.5% with one month, 8.3% with none. [AB for N; SEC for rates] — [Otago](https://otago.ac.nz/news/news/releases/otago834751.html); [BPS digest](https://bps.org.uk/research-digest/beat-procrastination-avoid-deadlines-unless-theyre-short). Very low response rates and a favour to others, so transfer is uncertain.
- **Design implication:** for a real distant deadline, ask for a *start* day and a first step, and show that on Today instead of the far date.

**Fake due dates (Untested; indirect evidence against)**
- In the seven-person field study, having a deadline did not predict completion within a week; importance, urgency and someone else waiting did. [FT] — [Bellotti et al. 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p735.pdf)
- **Design implication:** keep two meanings apart: "I plan to do this on…" (free to move, never overdue) and "must be done by…" (real, rare, visibly different).

### Inferences
- If self-chosen dates do not bind, their value is as a plan (when I will do it), as in the if-then evidence. That argues for letting dates move at no cost.

### Gaps
- No study of invented due dates inside a personal task app was found.

## 7. Breaking tasks down and wording them concretely

### Takeaway
Thinking about a task concretely got it done sooner in three small studies. Breaking a big goal into regular chunks raised effort slightly in one very large field experiment, and flexible chunks may last better than rigid ones. (Concrete wording: moderate to weak. Subgoals: moderate, small effect.)

### Cited Findings

**Concrete wording: verb plus object, how rather than why (Moderate to weak)**
- Three experiments (34, 50 and 51 students) with three weeks to return a questionnaire. People led to think concretely replied sooner. Study 1: 176 hours versus 504 on average. In Study 2, 2 of 25 never replied versus 10 of 25. [FT] — [McCrea et al. 2008](https://kops.uni-konstanz.de/server/api/core/bitstreams/3b8b10e2-4fff-4cb8-bc49-4d3e2f1a405c/content)
- Adding the three studies up (own calculation), 52 of 68 replied before the due date in the concrete groups versus 33 of 67 in the abstract groups. Limits: small samples, one-tailed tests, one easy task, third study borderline. No direct replication was found.
- **Design implication:** show the placeholder "Verb + what", and offer a rewrite hint only for a task that has been moved repeatedly; never block vague titles at capture.

**Subgoals and chunks (Moderate, small)**
- Preregistered field experiment, 9,108 crisis-line volunteers: turning "200 hours a year" into "4 hours a week" or "8 hours every two weeks" raised hours by about 8% over 12 weeks, about 4 minutes a week per person (d about 0.03 to 0.05). The flexible version faded more slowly (suggestive). After 12 weeks the difference was no longer significant. [FT] — [Rai et al. 2023](https://faculty.wharton.upenn.edu/wp-content/uploads/2018/07/2022_subgoals-granularity-and-flexibility_JAP.pdf)
- Two field experiments, almost 4,000 college students: goals about *doing tasks* raised task completion and course results; goals about *grades* did nothing. [AB] — [Clark et al., NBER](https://www.nber.org/papers/w23638.pdf)
- **Design implication:** for half-day or full-day tasks offer a split into sub-tasks, and phrase goals as actions; for long goals prefer "N per week or fortnight" over a daily quota.

### Inferences
- Listing ten sub-tasks at once may bring back the "too many goals" problem, so show one next step and fold the rest.

### Gaps
- No test of verb-first titles in a to-do app was found, and the best sub-task size is unknown.

### Cross-topic ranking of all mechanisms

"Usefulness" is the researcher's judgement for one person in a private, no-punishment app: likely gain against daily effort. Sorted by evidence, then roughly by usefulness.

| Mechanism | Evidence strength | Usefulness | Verdict |
|---|---|---|---|
| Few tasks open at once | Moderate (natural experiment, intervention, lab); number untested | High | Build as a soft, adjustable limit |
| Splitting big goals into flexible chunks | Moderate, small effect | High | Build; sub-tasks plus weekly or fortnightly targets |
| Capture outside the head | Moderate, indirect | High | Build; fastest possible Inbox |
| Real long deadline gets an early start day | Moderate for the problem; the fix is inferred | High | Build |
| Letting go of dead goals | Moderate, correlational | Medium to high | Build as neutral "Let go" plus Someday |
| Not defaulting to "quickest first"; showing value | Moderate (bias shown in lab and field) | Medium to high | Build as defaults, not lectures |
| Short breaks for energy | Moderate; no output gain | Medium | Keep, claim energy only |
| Hardest first | Moderate for confidence; no output effect | Medium | Optional sort |
| Concrete next step wording | Moderate to weak, no replication found | High | Build as a hint; cheap |
| Resume note when stopping | Moderate to weak, one research team | High | Build; cheap and uncommon |
| Weekly planning, under 10 minutes | Moderate to weak (one field experiment) | High | Build short and skippable |
| Daily plan with slack for surprises | Moderate to weak, correlational | High | Build; show total Effort |
| Limiting active goals | Moderate to weak | Medium | Soft hint only |
| Fixed Pomodoro intervals | Mixed; no output advantage | Medium | Keep widget, make lengths flexible |
| Timeboxing | Weak | Medium | Reuse Effort as a box |
| Time blocking by the hour | Untested against a list | Medium to low | Loose day slots first |
| Backlog "fresh start" | Untested; fits lapse research in earlier notes | High | Build, recoverable |
| Dismissal prompt for stale tasks | Untested; weak field data | High | Build, once per task |
| Someday and Waiting lists | Untested | Medium to high | Build simply |
| Closed daily list | Untested | Medium | Gentle default |
| Two-minute rule | Untested | Medium to low | Inbox processing only |
| Short capped list (Ivy Lee, MIT, 1-3-5) | Untested; numbers arbitrary | Medium | Up to 3 focus marks, no quota |
| Contexts | Untested | Low | Skip or tags |
| Eisenhower matrix, ABCDE | Untested; already covered by Priority and date | Low | Skip |
| Full GTD system | Weak (theory, vendor survey) | Low as a whole | Borrow parts |
| Easiest first | Weak, mostly against | Low | Do not default |
| Self-imposed, interim or fake deadlines | Not supported (retraction, failed replication, two negative studies); fake dates untested | Low | Do not build |
