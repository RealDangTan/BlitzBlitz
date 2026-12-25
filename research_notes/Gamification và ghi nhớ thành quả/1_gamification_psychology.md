# Behavioural evidence for gamifying a single-user task and habit app

How to read the tags. Every finding carries one:
- **[FULL]** I opened the full text and checked the relevant results. PDFs were read directly; PMC pages were read through an automated page reader.
- **[ABS]** I opened only an abstract, publisher record, official blog post or press article.
- **[SNIP]** I saw it only in search-result summaries; the source page was not opened. Check before quoting numbers.

Context labels: **lab**, **education**, **workplace**, **health/fitness**, **online platform**, **productivity app**. Almost nothing here was tested on one adult using an app they chose (or built) for themselves. Every use for that case is an extrapolation. Research cut-off: 23 December 2026.

## 1. What do meta-analyses say about gamification's effect, how large, how long, and is it just novelty?

### Takeaway
Gamification has a small positive average effect that shrinks when only rigorous studies or active controls are counted. It fades but usually does not vanish. The best-supported parts are progress feedback and goals, not points as such. Expect roughly g = 0.2 to 0.4 at best, not the "large effects" quoted online.

### Cited Findings
- **Education, Sailer & Homner 2020.** Cognitive g = .49 [.30, .69], k = 19, N = 1,686. Motivational g = .36 [.18, .54], k = 16, N = 2,246. Behavioural g = .25 [.04, .46], k = 9, N = 951. [FULL] — [Augsburg repository PDF](https://opus.bibliothek.uni-augsburg.de/opus4/files/109056/109056.pdf)
- **Same paper, rigorous studies only.** The motivational effect becomes non-significant: g = .22 [-.11, .56], k = 7, N = 1,063. So does the behavioural one: g = .27 [-.16, .70], k = 5, N = 667. Only the cognitive effect survives (g = .42). The authors say the motivational and behavioural effects "are not robust". [FULL] — [same PDF](https://opus.bibliothek.uni-augsburg.de/opus4/files/109056/109056.pdf)
- **Same paper, duration.** Interventions of a day or less had no reliable motivational effect (g = .19 [-.07, .45]). Those lasting over a month and up to half a year did (g = .59 [.39, .79]). This argues against "it is only novelty", but k is small (9 and 6). [FULL] — [same PDF](https://opus.bibliothek.uni-augsburg.de/opus4/files/109056/109056.pdf)
- **Education, Li, Hew & Du (online 2023, in print 2024).** Intrinsic motivation g = 0.257 [0.043, 0.471]; autonomy g = 0.638; relatedness g = 1.776; competence only g = 0.277 [0.001, 0.553]. The competence effect is called minimal. [ABS] — [Crossref record](https://api.crossref.org/works/10.1007/s11423-023-10337-7)
- **Education, 2023, 41 studies, N = 5,071.** Overall g = 0.822 [0.567, 1.078] with very high heterogeneity (I² about 94%). By duration: under 1 week 1.87, 1 week to 1 month 0.62, 1 to 3 months 0.52, 3 months to a semester 0.48, over a semester 3.30 (k = 5). The falling pattern up to a semester fits fading novelty; the last figure is implausibly large. [ABS, partial full text] — [PMC10591086](https://pmc.ncbi.nlm.nih.gov/articles/PMC10591086/)
- **2026 education meta-analyses still disagree on size.**
  - Mathematics motivation: g = .383 [.11, .66], 11 studies. [SNIP] — [Educational Psychology Review](https://link.springer.com/article/10.1007/s10648-025-10108-1)
  - Higher education: d = 1.12 [0.42, 1.83]. [SNIP] — [SAGE](https://journals.sagepub.com/doi/10.1177/21582440261421375)
- **Health/fitness, Mazeas et al. 2022 (RCTs on physical activity, 16 studies, N = 2,407).**
  - Overall g = 0.42 [0.14, 0.69]. Against inactive controls 0.58; against an equivalent non-gamified programme only 0.23 [0.05, 0.41].
  - About 14 weeks after the programme ended: g = 0.15 [0.07, 0.23], 5 studies. Before sensitivity exclusions this was not significant (0.09).
  - Dropping studies at high or unclear risk of bias made the overall effect non-significant (0.33 [-0.16, 0.81]). [FULL] — [PMC8767479](https://pmc.ncbi.nlm.nih.gov/articles/PMC8767479/)
- **Hamari et al. 2014** is a review of 24 empirical studies, not a meta-analysis. Most reported some positive results, dependent on context and users. [SNIP] — [Aalto record](https://research.aalto.fi/fi/publications/does-gamification-work-a-literature-review-of-empirical-studies-o/)
- **Novelty, education, Rodrigues et al. 2022.** 14 weeks, N = 756 programming students, gamified vs non-gamified. The effect started falling after 4 weeks, fell for 2 to 6 weeks, then partly recovered between weeks 6 and 10 (a U-shape). [ABS] — [Crossref record](https://api.crossref.org/works/10.1186/s41239-021-00314-6)
- **Novelty, fitness app, Koivisto & Hamari 2014.** In a survey of 195 users of a gamified exercise service, perceived enjoyment and usefulness declined with length of use. [SNIP] — [Tampere record](https://researchportal.tuni.fi/en/publications/demographic-differences-in-perceived-benefits-from-gamification/)
- **Negative long-run case, education, Hanus & Fox 2015.** Over a 16-week course, the class with badges and a leaderboard ended less intrinsically motivated, with lower exam scores through that drop. It compared two classes and involved social comparison. A 2018 corrigendum exists; I did not see its content. [SNIP] — [UCLA summary](https://www.smhp.psych.ucla.edu/pdfdocs/gamil.pdf), [dblp corrigendum entry](https://dblp.org/rec/journals/ce/HanusF18)
- **Points added nothing to plain tracking, walking app.** Zuckerman & Gal-Oz 2014, study 2: 59 students, 10 days. Plain measurement plus goal vs points vs leaderboard showed no significant difference. Most users called points meaningless. Study 1: walking rose from 20 to 30 min/day with tracking plus a goal (n = 30, no control group). [FULL] — [paper PDF](https://runi.ac.il/media/whrh3e33/deconstructing-gamification.pdf)
- **The non-game ingredient is well supported.** Harkin et al. 2016, 138 randomised studies, N = 19,951: prompting people to monitor goal progress improved goal attainment, d = 0.40 [0.32, 0.48]. It worked better when physically recorded (0.43 vs 0.29). It worked better when privately monitored but reported to someone (0.47, 95 comparisons) than when kept fully private (0.19, 14 comparisons). The public figure (0.55) rests on only 3 comparisons with a confidence interval that includes zero (-0.16 to 1.26), so do not claim that going public helps. (Corrected by the coordinator after checking the full-text table.) [FULL] — [White Rose repository](https://eprints.whiterose.ac.uk/id/eprint/87431/)
- **Consent matters, workplace.** A sales-game field experiment raised positive mood among employees who accepted the game and lowered it among those who did not; performance did not improve. [SNIP] — [Mollick & Rothbard, SSRN](https://papers.ssrn.com/abstract=2277103)

### Inferences
- **Against the pop version** ("gamification boosts engagement by X%"): the honest average is small, and part of it is ordinary goal-setting and self-monitoring. A clear record of finished work is probably worth more than the XP number on top.
- Education effects lean on classmates and teachers (relatedness has the largest effect). A single-user app has none of that, and private monitoring is the weaker case (d = 0.19). Expect the low end.
- The strongest point in a self-chosen app's favour is consent. That is also untested for this exact case.
- Do not judge the XP system in its first month. A fair check comes after week 10.

### Gaps
- No meta-analysis or long trial of gamified personal to-do apps with solo users was found.
- No study separates XP, levels and streaks over more than a few months in a self-chosen app.
- Springer and SAGE pages for the 2026 meta-analyses were not opened, so their bias checks are unknown.

## 2. When do points-like rewards undermine intrinsic motivation, and what does self-determination theory imply for XP and levels?

### Takeaway
Undermining is real but conditional. It appears for expected, tangible rewards on activities the person already enjoys. It does not appear for dull tasks, unexpected rewards, or praise that informs rather than controls. XP on chores is low risk; XP on hobbies is the risky part. Points and levels raise quantity, not quality or felt competence.

### Cited Findings
- **Lab, Deci, Koestner & Ryan 1999 (128 studies), free-choice behaviour.**
  - Engagement-contingent rewards d = -0.40, completion-contingent -0.36, performance-contingent -0.28; all tangible rewards -0.34.
  - Unexpected tangible rewards: d = 0.01 (no effect).
  - Positive feedback: d = +0.33. [FULL] — [paper PDF](https://leeds-faculty.colorado.edu/dahe7472/deci%201999.pdf)
- **Same paper, boundary conditions.**
  - In studies that varied interest, rewards undermined interesting tasks (d = -0.68) but not dull ones (d = +0.18, n.s.).
  - Rewards signalling less than top performance were among the worst (d = -0.80 to -0.88).
  - Praise that informs beat no feedback (d = +0.66). Praise phrased as control ("just as you should") was worse than none (d = -0.44). Those rest on only 3 to 4 studies.
  - Effects on self-reported interest are much smaller (about -0.07 for tangible rewards). [FULL] — [same PDF](https://leeds-faculty.colorado.edu/dahe7472/deci%201999.pdf)
- **The critics, Cameron, Banko & Pierce 2001.** Rewards have no pervasive negative effect. They help on low-interest tasks. They hurt only on high-interest tasks when tangible, expected and loosely tied to performance. Rewards tied to performance level raise motivation or leave it unchanged. [ABS] — [PMC2731358](https://pmc.ncbi.nlm.nih.gov/articles/PMC2731358)
- **Where the camps agree and differ.** Both accept no harm on dull tasks, benefit from verbal praise, and harm from expected tangible rewards on interesting tasks. They still disagree about performance-contingent rewards. Sources as above.
- **Mixed settings, Cerasoli et al. 2014 (k = 183, N = 212,468).** Intrinsic motivation predicts quality (ρ = .35) more than quantity (ρ = .26). Incentives predict quantity better. Intrinsic motivation still predicts performance when incentives exist, but less when they are tied directly to output (ρ = .30 vs .45 when indirect). The data are largely correlational. [FULL] — [paper PDF](https://hillkm.com/EDUC_712/Cerasoli_Nicklin_Ford_2014.pdf)
- **Lab/online, Mekler et al. 2017 (N = 273, about 22 min, image tagging).** Points, levels and leaderboards raised the number of tags (ηp² = .10). They did not change tag quality, felt competence or intrinsic motivation. The authors conclude the elements worked as extrinsic incentives. They neither helped nor harmed motivation. [FULL] — [paper PDF](https://glassmanlab.seas.harvard.edu/annotated_works/mekler17.pdf)
- **Conflicting result, online simulation, Sailer et al. 2017.** Badges, leaderboards and performance graphs did raise felt competence and task meaning; avatars, stories and teammates raised relatedness. [SNIP] — [Augsburg repository PDF](https://opus.bibliothek.uni-augsburg.de/opus4/files/109059/109059.pdf)
- **After rewards stop, Goswami & Urminsky 2017.** Engagement dips briefly, then returns to or above baseline. The authors read the dip as wanting a break, not lost intrinsic motivation. This challenges a central reading of the classic lab studies, which often measured straight after the reward. [SNIP] — [University at Buffalo record](https://researchconnect.buffalo.edu/en/publications/the-dynamic-effect-of-incentives-on-postreward-task-engagement/). Deci et al. dispute that the effect is transitory, using delayed-measure studies, almost all with children. [FULL] — [paper PDF](https://leeds-faculty.colorado.edu/dahe7472/deci%201999.pdf)

### Inferences
- **Against the pop version** ("rewards kill motivation", or its opposite "points motivate"): both are too broad. The question is whether the person already enjoys the activity.
- XP is not money. It is closer to feedback, so harm should be milder than in the lab. That is reasoning, not a tested result.
- **Keep** XP for chores, admin and work tasks.
- **Change** XP for enjoyable habits (reading, music, sport for fun). Let the user turn XP off per habit, or just record that it happened.
- **Change** the meaning of a skill level. A level computed from hours or effort says "time spent", not "better at it". Mekler's null suggests a bare number does not create competence. Showing the actual finished work behind each level gives the number informational content.
- **Autonomy**: let the user set, edit or switch off XP rules. Avoid "should" wording anywhere in praise.
- **Surprise achievements** are the safest reward type in the undermining data (d = 0.01). Pre-announced badges steer more but carry more risk.

### Gaps
- No trial tests XP on hobby versus chore tasks in the same person.
- Deci et al. and Cameron et al. never fully reconciled on performance-contingent rewards. I found no recent preregistered large-scale resolution.

## 3. Streaks: do they help persistence, what happens when they break, and which designs reduce the damage?

### Takeaway
Visible intact streaks raise continuation; visible broken streaks lower it, sometimes below having no log at all. Damage shrinks with repair, spare days and not blaming the user. A streak that resets to zero is a loss, so an app with a hard-reset streak still punishes, even if it never deducts XP.

### Cited Findings
**What streaks do**
- **Silverman & Barasch 2023, seven studies.** Share choosing to continue, intact vs broken log. [FULL] — [University of Delaware PDF](https://udspace.udel.edu/bitstreams/7e3e3b64-8bf2-4527-ac93-94a160358165/download)

| Study | Task | Intact | Broken | No log |
|---|---|---|---|---|
| 2 (N = 601) | real exercises | 66% | 58% | n/a |
| 3 (N = 602) | language app | 92% | 45% | 65% / 61% |
| 4 (N = 601) | vocabulary | 66% | 48% | 55% |
| 5 (N = 805) | games | 83% | 68% | 78% |

  - In study 3 the two "no log" figures are for the same behaviour patterns without a log, so the log itself caused much of the swing.
  - Participants were mostly paid online workers in one short session. The field study (980 employees, 30-day step challenge) agrees but is correlational.
  - Effects did not depend on streak length, up to 20. Longer streaks are untested.
- **Real field trial, education, Aulagnon et al. 2025.** 60,000 Peruvian pupils over six weeks of messages.
  - Highlighting streaks raised weeks active among users by 9.4 percentage points, vs 6.9 for personalised reminders. Reminders were better at getting pupils to start (3.8 vs 2.8 points).
  - Overall use was similar for the two, and there was no discouragement effect. Only 5.3% of controls used the platform at all.
  - Learning gains of about 0.13 to 0.17 SD rest on the 2.3% who sat the test. [FULL, 2026 working-paper version] — [IPR WP-26-05](https://www.ipr.northwestern.edu/documents/working-papers/2026/wp-26-05.pdf), [NBER w34173](https://www.nber.org/papers/w34173)
- **Escalating streak pay, Mehr et al. 2025.** Six preregistered studies, N = 4,493: people did more work under pay that rose with consecutive tasks than under larger flat pay. These were short paid online tasks (payments of about 1, 2 then 3 cents). [ABS] — [RePEc abstract](https://ideas.repec.org/a/eee/jobhdp/v187y2025ics0749597825000032.html), [Wharton interview](https://knowledge.wharton.upenn.edu/?p=37249)

**The cost of streaks**
- **Natural experiment, developers, Moldon et al. 2021.** After GitHub removed its streak counters in 2016:
  - Weekend activity fell slightly, and long streaks became rarer. Among streaks of 14+ days, 4.4% passed 100 days before vs 2.0% a year later.
  - Within streaks of 60+ days, days with only a single contribution fell from 36% to 32%. The authors read these as token work to keep the counter alive. [FULL] — [arXiv 2006.02371](https://arxiv.org/abs/2006.02371)
- **Rigid routine loses to flexible routine, health/fitness, Beshears et al. 2021.** 2,508 employees, 4 weeks of gym payments. The flexible group made 0.19 more visits a week during, and about 0.10 to 0.11 more in weeks 1 to 10 after. No difference after week 11. People paid only for a fixed time slot kept less of the habit. [ABS, partial full text] — [PMC8734590](https://pmc.ncbi.nlm.nih.gov/articles/PMC8734590)

**What reduces the damage**
- **Repair.** Continuation was 93% with an intact streak, 69% broken, 85% broken but repairable (N = 601). [FULL] — [Silverman & Barasch PDF](https://udspace.udel.edu/bitstreams/7e3e3b64-8bf2-4527-ac93-94a160358165/download)
- **Not blaming the user.** Continuation was 53% intact, 42% when the break was the app's fault, 29% when it was the user's own (N = 802). [FULL] — [same PDF](https://udspace.udel.edu/bitstreams/7e3e3b64-8bf2-4527-ac93-94a160358165/download)
- **Emergency reserve, Sharif & Shu, step-count field experiment** (273 randomised, 4 weeks).
  - A goal of "7 days with 2 skip days" met the target 4.00 days a week. "5 days" got 3.11 and "7 days, no skips" 2.83.
  - After a miss covered by a skip, 55% hit the goal next day vs 37% in the strict group. People chose when to use skips, so that comparison is not clean. [FULL, working paper] — [Wharton PDF](https://marketing.wharton.upenn.edu/wp-content/uploads/2016/10/Designing-More-Effective-Goals-by-Using-Emergency-Reserves-A-Field-Experiment.pdf)
  - The published follow-up has five studies with the same conclusion. [SNIP] — [OBHDP 2021](https://ideas.repec.org/a/eee/jobhdp/v163y2021icp17-29.html). A small student thesis on diet found no benefit (11 people in the reserve group). [SNIP] — [Utrecht thesis](https://studenttheses.uu.nl/handle/20.500.12932/44466)
- **Reward for coming back, Milkman et al. 2021 megastudy** (61,293 gym members; 53 programmes, 4 weeks). The top programme paid a bonus worth US$0.09 for returning after a missed workout: +0.40 visits a week, +27% vs placebo, and +16% vs the basic programme of planning, reminders and small rewards. A second version at US$0.16 gave +23%. The authors warn that top results are inflated. Only 8% of programmes had a measurable effect after the 4 weeks. [FULL] — [Nature paper PDF](https://www.gwern.net/doc/statistics/prediction/2021-milkman.pdf)
- **Duolingo's own tests** (company-reported relative changes; no sample sizes or confidence intervals).
  - Making one small lesson enough to extend the streak, separate from the daily goal: day-14 retention +3.3%, daily actives +1%. Fewer learners then hit their daily goal. [ABS] — [Duolingo 2020](https://blog.duolingo.com/improving-the-streak)
  - Weekend pass: 4% more likely to return a week later, 5% less likely to lose the streak. [ABS] — [Duolingo 2017](https://blog.duolingo.com/how-streaks-keep-duolingo-learners-committed-to-their-language-goals)
  - Two streak freezes instead of one: +0.38% daily actives, reportedly without more days off. [ABS] — [Duolingo 2022](https://blog.duolingo.com/how-duolingo-streak-builds-habit)
- **A single miss does not ruin a habit.** Lally et al. 2010 (96 volunteers): missing one opportunity did not materially affect habit formation, though very inconsistent people did not form habits. [SNIP] — [UCL summary](https://www.ucl.ac.uk/news/2009/aug/how-long-does-it-take-form-habit). A 2024 review found medians of 59 to 66 days and a range of 4 to 335. [SNIP] — [PMC11641623](https://pmc.ncbi.nlm.nih.gov/articles/PMC11641623/)
- **"What-the-hell" effect.** I found no meta-analysis or strong replication for goal lapses in general. A failed replication sometimes listed under that name concerns cheating (d = -0.04), not lapses. [SNIP] — [FORRT atlas](https://forrt.org/flora-replication-atlas/doi/10.1037/e722852011-095/)

### Inferences
- **Against the pop version** ("never break the chain", "21 days"): one miss has little effect on the habit itself. The harm comes from how the app shows it.
- **"No punishment" is incomplete while the streak resets to zero.** Under the provisional +1 to +10 bonus, a user on day 10+ who misses once drops from +10 to +1. That is a small hidden fine plus a visible zero.
- **Keep** a streak only as a light signal. It helps continuing more than starting.
- **Change**, best supported first:
  1. Automatic spare days per week, framed as part of the goal ("7 days with 2 spare"), not as a purchased rescue.
  2. A repair path after a miss.
  3. A small comeback bonus on the first day back. This has better field evidence than a growing daily bonus.
  4. Never headline a broken streak. Show totals that cannot fall ("18 of the last 30 days", "142 times so far").
  5. Neutral wording that does not put the break on the user.
- **Consider dropping** the whole-app daily streak for tasks. Tasks do not recur naturally, and a daily counter invites token tasks and weekend work, as on GitHub. A per-habit weekly count fits better.
- Duolingo's metric is retention in Duolingo. "Opened the app" is not "lived better", so its results transfer weakly.

### Gaps
- No published trial compares a hard-reset streak with a "rolling 30 days" display.
- No evidence on breaking very long private streaks (100+ days).
- The best number of spare days is unknown. One study used two a week, or the monthly equivalent.

## 4. Goal gradient, endowed progress, fresh starts, variable rewards, loss framing: how strong is each?

### Takeaway
Goal gradient is solid, but it has a flip side: effort drops right after each level-up. Endowed progress and variable rewards rest on few, mostly original-author studies. Fresh starts are real correlations with double-edged causal effects. Loss framing works in some paid trials, but not durably, and conflicts with a kind, no-guilt app.

### Cited Findings

| Mechanism | Strength of evidence (my grading) |
|---|---|
| Goal gradient | Good: several fields and methods |
| Post-goal drop | Good: loyalty cards, badges, ranks |
| Endowed progress | Moderate to weak: small originals, no preregistered replication found |
| Fresh start | Moderate: archival plus one large field trial; can backfire |
| Uncertain rewards | Weak to moderate: one research group |
| Loss framing | Mixed: works in one paid trial, fades after |

- **Goal gradient, consumer field, Kivetz et al. 2006.** In a café "buy ten, get one free" scheme, the gap between purchases shrank 20% (0.7 days) as the reward neared. Purchases slowed again after the reward, then re-accelerated. [FULL] — [Columbia PDF](https://business.columbia.edu/sites/default/files-efs/pubfiles/1200/goalgradient.pdf)
- **Goal gradient, lab, Devine et al. 2025.** About 80 students worked more efficiently near the end of a progress bar, replicating the group's earlier result. They also looked at the bar more as they neared the end. [FULL] — [McGill PDF](https://otto.lab.mcgill.ca/papers/devine_et_al_2025.pdf)
- **After the badge, online platform, Anderson et al. 2013.** On Stack Overflow, the rewarded action rose before a badge and returned to near baseline almost at once after it. Part of the effort was moved from other useful actions. [FULL] — [WWW 2013 PDF](https://archives.iw3c2.org/www2013/proceedings/p95.pdf). A later paper reports that at least 40% of highly active users showed little or no steering. [SNIP] — [arXiv 2002.06160](https://arxiv.org/pdf/2002.06160.pdf)
- **After the rank, online platform, Goes et al. 2016.** Contributions rose before each rank and dropped significantly after; the lift shrank at higher ranks. The closest evidence found on levels. [SNIP] — [RePEc abstract](https://ideas.repec.org/a/inm/orisre/v27y2016i3p497-516.html)
- **Missing a goal costs, consumer field, Wang et al. 2016.** 95,532 hotel loyalty members got stretch targets; 80% missed. Reaching the target raised later purchases; missing it reduced them, most for the most loyal. The success/failure split was not randomised. [ABS] — [RePEc abstract](https://ideas.repec.org/a/inm/ormksc/v35y2016i4p565-575.html)
- **Endowed progress.** 300 car-wash cards: 34% redeemed with two free stamps vs 19% without. [SNIP] — [RePEc record](https://ideas.repec.org/a/oup/jconrs/v32y2006i4p504-512.html). Kivetz's version (108 customers): 12.7 vs 15.6 days to finish, p < .05. [FULL] — [Columbia PDF](https://business.columbia.edu/sites/default/files-efs/pubfiles/1200/goalgradient.pdf)
- **Fresh start.**
  - Searches for "diet", gym visits and goal commitments rise after new weeks, months and birthdays; the studies are archival. [SNIP] — [Management Science 2014](https://pubsonline.informs.org/doi/fpi/10.1287/mnsc.2014.1901)
  - Framing a future savings date as a fresh start raised contributions over the next eight months (N = 6,082). [SNIP] — [PubMed](https://pubmed.ncbi.nlm.nih.gov/34366557/)
  - Resetting performance metrics helps people who were doing badly and can hurt those doing well. [SNIP] — [UCLA Anderson summary](https://anderson-review.ucla.edu/reset/)
  - People can slack off in anticipation of an upcoming landmark. [SNIP] — [Koo, Dai et al.](https://anderson-review.ucla.edu/wp-content/uploads/2021/03/Koo-Dai-Mai0Song_TemporalLandmark2020_SSRN-id3621221.pdf)
- **Variable rewards.** People worked harder for an uncertain reward than for a larger certain one, only when focused on the process. [SNIP] — [JCR 2015](https://econpapers.repec.org/RePEc:oup:jconrs:doi:10.1086/679418). A follow-up found that uncertain rewards made people less willing to start but more likely to repeat, provided the uncertainty resolved at once. [SNIP] — [Chicago Booth Review](https://www.chicagobooth.edu/review/how-offering-random-rewards-can-shape-customer-behavior)
- **Loss framing.**
  - The base theory replicates: 12 of 13 contrasts, 19 countries, n = 4,098. These are choices between gambles, not habits. [SNIP] — [Columbia summary](https://www.publichealth.columbia.edu/news/global-study-confirms-influential-theory-behind-loss-aversion)
  - Steps trial, 281 adults, 13 weeks: money taken away for misses met the goal on 45% of days vs 30% for controls. Gain and lottery versions did not differ significantly from control. No lasting effect afterwards. [SNIP] — [PubMed](https://pubmed.ncbi.nlm.nih.gov/26881417/)
  - BE ACTIVE, heart-risk patients: gamification with points lost for misses and five levels gave +538 steps a day at 12 months. Six months after the programme the gamification-only gain (+460) was not significant vs control. [SNIP] — [ACC summary](https://www.acc.org/Latest-in-Cardiology/Articles/2024/04/02/17/02/sun-8am-be-active-acc-2024)
  - In the gym megastudy, letting people *choose* gain or loss framing was among the top five programmes (+19%). Assigned loss framing was not among the standouts. [FULL] — [Nature paper PDF](https://www.gwern.net/doc/statistics/prediction/2021-milkman.pdf)

### Inferences
- **Against the pop version** ("losses hurt twice as much, so threaten to take things away"): the gamification evidence is thinner than the slogan, gains fade, and most trials used real money. Rejecting punishment costs little that is proven to last.
- **Keep** visible progress to the next level.
- **Change** the moment after a level-up. Expect a slump, so carry surplus XP over and show a nearby next step. Some rest there is healthy, not a fault.
- The provisional level formula, 25 × n × (n − 1) total XP, makes each next level cost 50 × n XP, so the finish line keeps moving away exactly where rank effects already weaken. Prefer steady or slowly growing gaps, or small sub-steps.
- **Endowed progress**: use only honest head starts, such as counting work already done before install. Fake stamps shown to someone who knows the rules are unlikely to work.
- **Fresh start**: use new weeks and months as gentle invitations after a bad patch. Do not wipe good records at the turn of a month.
- **Variable rewards**: fine as an occasional surprise animation. Not worth building loot mechanics.

### Gaps
- No preregistered replication or meta-analysis of endowed progress or the fresh start effect was found.
- The Dai reset study, Goes et al., Patel et al. and BE ACTIVE were not opened in full.
- Whether any of this applies to someone who wrote the XP rules themselves is unknown.

## 5. Points on self-reported tasks: gaming, Goodhart's law, task-splitting and easy-task bias

### Takeaway
The clearest danger for this app. People drift to easy tasks under load even without points, and points steer effort toward whatever they count. A solo user has nobody to fool, so the risk is not fraud but quiet drift: splitting tasks, choosing small ones, and organising life to suit the scoring.

### Cited Findings
- **Easy-task bias, workplace, KC et al. 2020.** 233,880 emergency-department visits, 84 providers.
  - Each extra patient on a doctor's load raised the odds of picking an easier case by 8%.
  - Easy picks raised patient counts but lowered complexity-adjusted output. Doing harder cases was linked to later learning.
  - Lab part (365 online workers): 76% chose the easy task under high load vs 64% under low load, explained by fatigue and the sense of progress. [FULL] — [paper PDF](https://www.gwern.net/doc/economics/experience-curve/2020-kc.pdf)
  - **Integrity note.** Francesca Gino is a co-author, and other papers of hers face data-fraud allegations. [SNIP] — [Data Colada](https://datacolada.org/109). I found nothing naming this paper but did not check an audit record. The main result comes from hospital records; treat the lab part more cautiously.
- **Direct evidence, gamified task manager, Diefenbach & Müssig 2019 (Habitica).**
  - One in-depth interview case, then 45 users for two weeks. All experienced some counterproductive effects.
  - Examples: being punished in especially productive periods for not ticking tasks off in time; relabelling tasks as open-ended habits to avoid punishment.
  - The more users found the rewards inappropriate, the more such effects, and these predicted the change in motivation. [SNIP; paywalled, LMU page timed out] — [LMU record](https://epub.ub.uni-muenchen.de/77668), [DOI](https://doi.org/10.1016/j.ijhcs.2018.09.004)
  - A later paper reports from it that only 49% of users found Habitica's rewards appropriate. [FULL of the citing paper] — [Lieder et al. 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC10998180/)
- **Points set by long-term value can help.**
  - Lieder et al. 2019: four experiments where to-do points matched each task's long-term value; people procrastinated less and wasted less time on unimportant tasks. [SNIP] — [MPI record](https://is.mpg.de/publications/liederetal2019prostheses)
  - In one with 120 people and writing assignments, 85% finished everything vs 56% without the tool. It handled only short lists and was not field-tested. [ABS] — [Scientific American](https://www.scientificamerican.com/article/cognitive-prosthesis-enhances-productivity/)
- **Points for a real habit, Lieder et al. 2024.** 118 analysed, 21 days, drinking water before meals. A chatbot with points gave 14.7 of 21 days vs 11.6 in both controls. Reminders and praise without points did nothing extra. After points ended there was no difference, and habit strength was equal in all groups. Points earned per action fell as the habit strengthened; misses lost points. [FULL] — [PMC10998180](https://pmc.ncbi.nlm.nih.gov/articles/PMC10998180/)
- **Fixation on the game, language app.** Interviews with 15 Duolingo users plus forum posts describe users chasing points and rank at the expense of learning; competitiveness is one cause. [ABS] — [arXiv 2203.16175](https://arxiv.org/abs/2203.16175)
- **Goal-setting side effects.** A review essay argues that narrow targets make people neglect what is not counted and can lower intrinsic motivation. An argument piece, not a meta-analysis. [SNIP] — [Ordóñez et al. 2009, HKS](https://www.hks.harvard.edu/publications/goals-gone-wild-systematic-side-effects-overprescribing-goal-setting)

### Inferences
- **The provisional XP table pays small tasks far more per hour.** My arithmetic, assuming a half day is 4 hours and a full day is 8:

| Effort | XP | XP per hour |
|---|---|---|
| 15 min | 10 | 40 |
| 30 min | 20 | 40 |
| 1 hour | 30 | 30 |
| Half day | 40 | 10 |
| Full day | 50 | 6.25 |

- A full day split into 32 quarter-hour tasks earns 320 XP instead of 50, a 6.4-fold gain. That pushes the same way as the easy-task bias. **Change this first.**
- Options:
  1. XP proportional to time (about 10 per 15 minutes, so a full day is about 320). Splitting then gains nothing.
  2. Keep it flatter, but pay the bonus on finishing the parent project, so splitting is neutral and finishing big things is what shines.
  3. Show no XP while choosing tasks; reveal it only on completion. This keeps priority, not points, in charge of the order.
- If XP measures effort only, say so plainly and never rank tasks by XP. A high-XP day of trivia must not look better than one hard, important task.
- A fixed 10 XP for every habit makes adding tiny habits the cheapest route to levels. Capping daily habit XP or letting it fade as a habit settles would limit that. The fade idea comes from Lieder 2024, but no lasting benefit was shown there.
- Breaking work into sub-tasks is good planning. The scoring should not reward or punish it.
- **Against the pop version** ("small wins build momentum"): small wins feel good and can still lower real output.

### Gaps
- No study measures task-splitting or self-cheating by solo users of a self-reported XP app.
- The full Habitica list of effects was not readable; get the paper before copying or avoiding specific mechanics.

## 6. Does measuring an activity make it less enjoyable, and when?

### Takeaway
It can. Counting raised output but lowered enjoyment for activities done for fun. It did not for activities framed as useful, and it tended to raise enjoyment when people had an output goal. The evidence is one paper with short student studies and no direct replication found.

### Cited Findings
- **Etkin 2016, lab plus day-long field studies.** [FULL] — [Wharton PDF](https://marketing.wharton.upenn.edu/wp-content/uploads/2016/10/Etkin-Jordan-11-12-15-Hidden-Cost.pdf)

| Study | N | Output, counted vs not | Enjoyment (1 to 7), counted vs not |
|---|---|---|---|
| Colouring | 105 | 8.7 vs 6.9 shapes | 4.6 vs 5.1 (p = .062) |
| Walking, chose the pedometer | 95 | more steps | 4.8 vs 5.3 (p = .030) |
| Walking, optional viewing | 100 | more steps | 4.4 vs 5.2 (p = .004) |
| Reading, optional viewing | 66 | 16.7 vs 14.4 pages | 4.7 vs 5.4 (p = .020) |

- **Same paper, later behaviour.** Once counting stopped, people read less. Offered more reading, 27% of the counted group continued vs 48.5% of the uncounted.
- **Same paper, conditions.**
  - No loss of enjoyment when reading was framed as useful (N = 310).
  - With a goal to read as much as possible, the effect flipped to slightly positive (N = 300, p = .079).
  - The author suggests little harm when counting is integral to the activity.
  - Volunteering for tracking did not protect enjoyment. Most people wanted the numbers and wrongly predicted no harm.
  - The author warns that adding tracking and then removing it may be worst.
- **Contrary broader evidence.** A review of 71 papers, cited in the press, concluded that fitness tracking has a positive effect on motivation to be active. I did not open the review. [SNIP] — [Discover](https://www.discovermagazine.com/health/does-digital-fitness-tracking-actually-make-us-healthier)
- **Monitoring helps goals.** d = 0.40 across 138 studies (see section 1). [FULL] — [White Rose repository](https://eprints.whiterose.ac.uk/id/eprint/87431/)

### Inferences
- **Against the pop version** ("tracking ruins everything" or "what gets measured gets managed"): measuring helps goal-directed work and can sour leisure. Several key p-values sit near .05 and samples are small, so treat this as a warning, not a law.
- **Keep** counting for work and purposeful habits.
- **Change** for leisure habits: tick only, no quantities, no XP by default.
- Etkin's harm came from watching the count *during* the activity. Recording afterwards may be milder; that is untested. Avoid live XP counters.
- A record of *what* was done (words, photos, outcomes) is not the output count Etkin tested. It may avoid the harm.
- Build XP so it can be hidden without losing history, but do not switch it on and off carelessly.

### Gaps
- No independent direct replication of Etkin was found, and no test over months.

## 7. Does a virtual companion or mascot help motivation or wellbeing?

### Takeaway
Evidence is thin. A pet or character can raise use of an app, mostly in the short run; effects on the real goal are small, temporary or absent. A sad or shaming character looks risky. No controlled evidence was found that a mascot evolving with level adds anything for an adult using an app alone.

### Cited Findings
- **Adults, quitting smoking, "Inner Dragon" RCT 2024** (500 randomised, 8 weeks). An evolving pet dragon in the app raised engagement and programme use but did not significantly change quitting. Within the pet group, heavier players did better, which may be self-selection. [SNIP; page returned empty] — [JMIR 2024](https://jmir.org/2024/1/e50963)
- **Children, virtual dog, cluster RCT 2024** (303 analysed, 19 sites). No significant effect on moderate-to-vigorous activity at 3 months (+3.9 min) or 6 months (-6.0 min). Sedentary time fell 21.7 min/day at 3 months but not at 6. The paper's positive headline is stronger than its main results. [FULL] — [PMC11109260](https://pmc.ncbi.nlm.nih.gov/articles/PMC11109260/)
- **Pilot RCT, virtual pet game vs step tracker.** Small effects on steps, autonomy, competence and relatedness; the authors call for a definitive trial. [SNIP] — [University of Victoria record](https://dspace.library.uvic.ca/items/47d2a509-2a7c-443f-87ec-b40a01f40d9e)
- **Negative feelings from the pet, Fish'n'Steps 2006** (19 people, 14 weeks). Fish growth and mood followed step counts. The paper's lesson was to encourage rather than give negative reinforcement. [SNIP] — [SciSpace summary](https://typeset.io/papers/fish-n-steps-encouraging-physical-activity-with-an-2a7enirl7j). A later paper reports that when the fish looked bad, people stopped looking at the tank and some quit. [FULL of the citing paper] — [Zuckerman & Gal-Oz PDF](https://runi.ac.il/media/whrh3e33/deconstructing-gamification.pdf)
- **Humanlike helpers can backfire, lab, Kim et al. 2016.** In six experiments, players enjoyed a game less when help came from a humanlike helper, because they felt less autonomous. [SNIP] — [RePEc abstract](https://econpapers.repec.org/RePEc:oup:jconrs:v:43:y:2016:i:2:p:282-302.)
- **Closest match to a solo adult user, Zhou & Zhu 2026.** One person's 9-month self-study of a virtual-pet self-care app during seasonal depression. Early use brought real self-care and emotional connection. Later use became reward-driven, which the author links to addiction. n = 1. [ABS] — [Chalmers record](https://research.chalmers.se/en/publication/552903)
- **Popular pet self-care apps** (e.g. Finch): I found no controlled trial, only store pages and essays. One critic reported feeling more guilty than cared for. [SNIP] — [Slate 2026](https://slate.com/technology/2026/09/finch-app-self-care-wellness-review.html)

### Inferences
- **Keep** the mascot for warmth and identity, not as a proven motivator. It is a taste choice, and a legitimate one.
- **Rules for it**: never sad, hungry or shrinking because of missed days; never lectures or says "should"; does not interrupt or steer; reacts to real finished work by naming it.
- Evolution with level inherits the post-goal drop. Few, meaningful stages tied to real milestones are safer than many small ones.
- Watch for the drift Zhou & Zhu describe: opening the app for the pet rather than for life. A useful check question is "would I do this task if the XP were hidden?"
- **Against the pop version** ("a cute pet makes habits stick"): the best adult trial moved app use, not the outcome.

### Gaps
- No trial isolates a mascot, or an evolving one, in an adult productivity app.
- No solid data on long-term wellbeing effects in healthy adults.
