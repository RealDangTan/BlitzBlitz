# Can a personal app honestly estimate how well its owner thinks and reasons?

Notes compiled 23 December 2026.

**How each source was checked.** Every citation carries one tag:
- **[F]** full text opened (some long pages were only read up to about 100,000 characters)
- **[A]** abstract or record page opened, full text not read
- **[S]** seen only as a search-engine summary or in a secondary source. Treat as unverified at source.
- **[calc]** my own arithmetic or simulation, not a published result

**Bottom line for the writer**
1. No study found supports inferring reasoning ability from task-manager data (completed tasks, timestamps, effort estimates, notes). The nearest evidence uses other data and trains on hundreds to thousands of people who also sat a test. A single-user app has no such training set.
2. Even the best published phone or social-media models (r about .4) barely narrow the range for one individual.
3. What can be measured honestly is narrower: how good the person's own forecasts are, how their time estimates compare with reality, and what evidence exists for each skill. These are track records, not ability scores.
4. Two hopeful assumptions are weaker than commonly claimed. Calibration feedback alone does not reliably improve calibration, and showing people their task durations did not improve objective estimates in the closest field study. Sell these features as self-knowledge, not as training that is proven to work.

---

## 1. Can cognitive ability be inferred from behaviour traces, writing or digital footprints?

### Takeaway
At group level, yes, modestly. For one individual the error stays almost as wide as knowing nothing. The one strong text result (R² about .57) came from a supervised model trained on thousands of tested 11-year-olds, not from asking a chatbot to judge someone's notes.

### Cited Findings
- **Facebook Likes.** Predicted vs measured intelligence: r = .39, n = 1,350 for that trait (overall study 58,000+ volunteers). Openness r = .43, Extraversion r = .40, other traits r = .17 to .30. The page does not report a retest reliability for the intelligence measure. — [Kosinski et al. 2013, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC3625324/) [F]
- **Smartphone logs and personality.** 624 volunteers, 30 days, 25.3 million events. Median cross-validated r: Extraversion .37, Conscientiousness .31, Openness .29, Agreeableness .05 (not predicted). Only two facets of emotional stability beat baseline. This study predicted personality, **not** cognitive ability. The sample skewed young and educated. — [Stachl et al. 2020, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC7395458/) [F]
- **Smartphone logs and personality, meta-analysis.** 21 studies: Extraversion r = .35, other traits r = .23 to .25. — [Marengo et al. 2023](https://doi.org/10.1111/jopy.12817) [A]
- **Smartphone logs and fluid intelligence.** German quota sample, N = 367, up to six months, 1,269,491 phone usages. Median cross-validated r = .43, interquartile range .35 to .51. The authors say cognitive ability shows up in behaviour "pervasively yet highly uniquely across individuals". Preprint (v1 Aug 2025, v2 May 2026), no peer review shown. — [Bergmann et al., PsyArXiv](https://sciety.org/articles/activity/10.31234/osf.io/adqre_v1) [A]
- **Nobody has settled how reliable such scores are.** A preregistration dated 2 Sept 2026 states there is no established standard for quantifying reliability of smartphone-derived fluid-reasoning scores, and sets out to develop one. Plan only, no results. — [Apel et al. 2026, PsychArchives](https://psycharchives.org/en/item/c6b66f47-37fe-4d8f-b85c-49fd400c2abd) [A]
- **Essays (strongest result found).** 10,511 essays of about 250 words written at age 11 (British cohort born 1958). Out-of-sample predictive **R²** for general cognitive ability: essay text .57, teacher assessment .62, genetics .15, all three together .70. Non-verbal ability was much weaker (.37). Motivation and behaviour were barely predicted (.03 to .11). The author warns that results from one 1958 cohort may not generalise. Conflict of interest: the author works for a genomics company. — [Wolfram 2025, Communications Psychology](https://pmc.ncbi.nlm.nih.gov/articles/PMC12229686/) [F]
- **LLM reading social posts, zero-shot, personality.** GPT-3.5/GPT-4 on Facebook updates: mean r = .29 (range .22 to .33). Accuracy differed by age and gender. — [Peters & Matz 2024, PNAS Nexus](https://doi.org/10.1093/pnasnexus/pgae231) [A]
- **LLM reading real interviews, personality.** 555 semi-structured interviews, three LLMs. Highest r = .27, Cohen's kappa below .10. The models were highly consistent across repeat runs, so consistency is not evidence of accuracy. They leaned towards moderate or high trait levels. Preprint. — [Zhu et al. 2025, arXiv](https://arxiv.org/abs/2507.14355) [A]
- **LLM in free chat, personality.** r = .17 to .37, mean .25. — [arXiv 2405.13052](https://arxiv.org/pdf/2405.13052) [S]
- **AI-edited writing weakens the signal.** An analysis of 880,000+ texts reported that LLM rewriting cut the accuracy of inferring author traits by about six percentage points. Intelligence was not the trait studied. — [Nature Human Behaviour press summary](https://www.natureasia.com/en/info/press-releases/detail/9427) [S]
- **Day-to-day fluctuation is measurable when the person takes repeated short tests.** 122 people, mean 25.5 assessments each. Reaction time R² above .70, accuracy R² .35 to .56, but much of that comes from age and stable differences between people. — [Hawks et al. 2023](https://doi.org/10.1016/j.bpsc.2022.12.002) [A]

### Inferences
What these numbers mean for **one person**, on an IQ-type scale (mean 100, SD 15), assuming a linear relation and normal errors [calc]:

| Evidence | Variance explained | 95% range around the estimate | Chance of ranking two random people correctly |
|---|---|---|---|
| No information | 0% | ±29 points | 50% |
| LLM personality inference, r = .29 | 8% | ±28 | 59% |
| Self-estimate, r = .33 | 11% | ±28 | about 61% |
| Facebook Likes, r = .39 | 15% | ±27 | 63% |
| Smartphone, r = .43 | 18% | ±26.5 | 64% |
| Essay model, R² = .57 | 57% | ±19 | about 77% |

- So "your reasoning is around 115", drawn from an r = .43 model, really means "somewhere between about 88 and 142".
- These figures are optimistic for this app. They come from models trained on people like those tested. A single-user app has no comparison sample and no test score to train on.
- Task data mostly reflects workload, job type, mood, how diligently the person logs, and how tasks are split. None of these is reasoning.

### Gaps
- No study found that predicts cognitive ability from to-do lists, task completions or effort estimates.
- No study found that tests LLM accuracy in judging an adult's **intelligence or reasoning** from notes or chats. The LLM evidence above is about personality.
- Settanni et al. 2018 meta-analysed digital traces against intelligence ([DOI](https://doi.org/10.1089/cyber.2017.0384) [A]), but the abstract gives no pooled figure.

---

## 2. How accurate are people's own self-assessments?

### Takeaway
Only moderately accurate (r about .3), with a strong tilt towards flattery. Self-ratings improve when the question is specific and the task is familiar and objective. "Dunning-Kruger" is largely, though perhaps not wholly, a statistical artefact and should not be used as a label.

### Cited Findings
- Across 22 meta-analyses, self-evaluation vs performance: mean r = .29 (SD .11; range .09 to .63). Accuracy was higher for specific domains and for objective, familiar, low-complexity tasks. — [Zell & Krizan 2014](https://doi.org/10.1177/1745691613518075) [A]
- Self-estimated vs measured cognitive ability: r = .33 (154 effect sizes, 41 studies). Validity was higher with a clearly specified comparison group and for numerical ability, and lower for reasoning speed. — [Freund & Kasten 2012](https://doi.org/10.1037/a0026556) [A]
- Community sample N = 929 with Raven's Advanced Matrices: r = .28, and self-estimates were inflated by d = 1.71. With appropriate tests, the Dunning-Kruger pattern was not found. The authors say reported effects are "mostly", not entirely, artefact. — [Gignac & Zajenkowski 2020](https://www.gwern.net/doc/iq/2020-gignac.pdf) [F]
- The same paper reports that Gold & Kuhn (2017) found self-estimated IQ fell about 5 points right after taking a test, but the correction was gone a week later. — [cited in Gignac & Zajenkowski 2020](https://www.gwern.net/doc/iq/2020-gignac.pdf) [S for the original]
- **Disputed.** A comment argues their null result depends on a recoding choice ([Hiller 2023](https://philpapers.org/archive/AVRCOG.pdf) [S]). A larger replication reported a small but significant effect ([Dunkel et al. 2023](https://pure.eur.nl/ws/portalfiles/portal/146015357/1-s2.0-S0160289622000988-main.pdf) [S]). Random-number simulations show that common self-assessment graphs create artefacts ([Nuhfer et al. 2016](https://doi.org/10.5038/1936-4660.9.1.4) [A]).
- Accuracy itself matters. Across five studies, both inflated **and** deflated views of one's own performance were linked to self-handicapping, poorer later performance, lower achievement and lower well-being. — [Kim, Chiu & Zou 2010](https://doi.org/10.1037/a0020555) [A]

### Inferences
- "How smart are you, 1 to 10?" is nearly worthless as data. "Could you do X unaided today?" is better, because specificity raises accuracy.
- A self-rating is worth storing **next to** evidence. The gap between the two is the interesting part.

### Gaps
- Whether repeated specific self-ratings by one person become more accurate over months was not found.

---

## 3. Which free or open instruments exist, and are they fit for repeated self-use?

### Takeaway
IPIP is the cleanest legally. ICAR, often called "public domain", now restricts use to academics and explicitly excludes testing yourself. HEXACO is free only for non-profit academic research. For reasoning items, the Open Matrices Item Bank (GPLv3) is the best openly licensed candidate found, but it lacks population norms and external validity data. Every reasoning test inflates with repetition.

### Cited Findings

**Comparison**

| Instrument | Measures | Reliability found | Licence | Repeated self-use |
|---|---|---|---|---|
| **IPIP** scales (incl. IPIP-NEO-120) | Big Five personality, not ability | Mean facet alpha above .80 for the 120-item form [S] | Public domain, any use including commercial | Good. No right answers to memorise. |
| **OMIB** | Figural reasoning | alpha = .92; no retest data | GPLv3 | Best option: 220 items allow fresh sets |
| **ICAR** | Several reasoning types | Not retrieved | Academic only, registration required | **Not permitted** |
| **CRT** (3 items) | Checking a tempting wrong answer, plus numeracy | alpha .62; retest r = .81 | Original licence not verified | Poor. Answers are well known. |
| **CRT-2** (4 items) | Same, less numeracy | alpha .51 | Not verified | Poor as an individual score |
| **NCS-6** | Enjoyment of thinking (self-report) | alpha and omega .86 to .90 | Article CC BY 4.0 with items printed | Acceptable, as a preference |
| **AOT, 13 items** | Openness to counter-evidence (self-report) | alpha about .84 | Not confirmed | Acceptable, as an attitude |
| **HEXACO-PI-R** | Six personality traits | Not on page | Non-profit academic research only | Contact authors first |
| **MBTI** | Four personality scales forced into 16 types | Scale retest .81 to .86 (publisher) | Proprietary | Do not use |

**Details and sources**
- **IPIP**: permission is "automatically granted" for any purpose, commercial or not. — [IPIP permission page](https://ipip.ori.org/newPermission.htm) [F]
- **IPIP-NEO-120**: built from 21,588 respondents. No retest evidence was found for this form. — [Johnson 2014](https://doi.org/10.1016/j.jrp.2014.05.003) and [NovoPsych review](https://novopsych.com/assessments/formulation/international-personality-item-pool-neo-120-item-version-ipip-neo-120/) [S]
- **IPIP in Vietnamese**: two translations are listed, one used with 500+ people in and near Hanoi. Items must be requested from the translators. No psychometric results are shown, and IPIP has not verified the translations. — [IPIP translations](https://ipip.ori.org/newItemTranslations.htm) [F]
- **ICAR restrictions**: distributed under "Scientific Use License 1", "exclusively available for academic use". Needs an academic affiliation. Items may not go on commercial or non-commercial homepages, and may not be obtained to test yourself. — [ICAR project, TU Dortmund](https://sms.statistik.tu-dortmund.de/en/research/projects/completed-research-projects/international-cognitive-ability-resource-icar/) [F]. **This conflicts** with the unmaintained older site, which still says "public-domain" ([icar-project.org](https://icar-project.org/) [F]), and with [Dworak et al. 2020](https://doi.org/10.1016/j.paid.2020.109906) [A]. The current page should be followed.
- **OMIB**: 220 items, about 2,561 to 2,572 medical-school applicants, mean age 19.3, 73% female. Unproctored and untimed. No norm tables. The authors say convergent and predictive validity data are not yet available. — [Koch et al. 2022](https://www.mdpi.com/2079-3200/10/3/41) [F]
- **MaRs-IB**: 80 abstract-reasoning items described as open-access, N = 659, ages 11 to 33; authors recommend further validation. Exact reuse terms not verified (page returned an error). — [Chierchia et al. 2019](https://doi.org/10.1098/rsos.190232) [A]
- **CRT stability**: first vs last attempt r = .81, and .76 beyond two years, N = 3,302. — [Stagnaro et al. 2018](https://doi.org/10.1017/s1930297500007695) [A]
- **CRT exposure inflates scores**: 44% of a community sample of 2,272 had met it or a similar task, worth d = .41 ([Stieger & Reips 2016](https://doi.org/10.7717/peerj.2395) [A]). Another study: 2.36 vs 1.48 out of 3, N = 142 ([Haigh 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5225989/) [F]). Group-level correlations survived repeat exposure across about 2,500 people ([Bialek & Pennycook 2018](https://doi.org/10.3758/s13428-017-0963-x) [A]), which does not make an individual's rising score meaningful.
- **CRT partly measures numeracy**: in one analysis numeric ability explained its predictive power and "reflection" added nothing. — [Sinayev & Peters 2015](https://doi.org/10.3389/fpsyg.2015.00532) [A]
- **CRT and CRT-2 reliability**: alpha .624 and .511; .705 combined. — [Thomson & Oppenheimer 2016](https://doi.org/10.1017/S1930297500007622) [F]
- **NCS-6**: correlates only .26 with the CRT, so liking to think is not the same as thinking well. — [Lins de Holanda Coelho et al. 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7545655/) [F]
- **AOT**: predicts reasoning-task performance, but **not** avoidance of myside bias, which the authors call very troubling. — [Stanovich & Toplak 2023](https://www.mdpi.com/2079-3200/11/2/27) [F]. An AOT measure used in two forecasting samples had alpha of only .64 and .24. — [Himmelstein et al. 2021](https://doi.org/10.1017/s1930297500008597) [F]
- **HEXACO**: a Vietnamese version exists. Public apps may not collect data with it. — [hexaco.org](https://hexaco.org/hexaco-inventory) [F]
- **Practice effects**: 122 studies, N = 153,185. Gains of .33 SD on the second attempt, .50 by the third, .52 by the fourth, then a plateau. Identical forms gained about .15 SD more on the second attempt. Expected gain for any one group varied widely (prediction interval -.30 to .96). — [Scharfen et al. 2018](https://www.gwern.net/doc/iq/2018-scharfen.pdf) [F]. An earlier meta-analysis found .26 (N = 134,436). — [Hausknecht et al. 2007](https://doi.org/10.1037/0021-9010.92.2.373) [A]
- **MBTI**: with 468 adults, no support for true either/or preferences or distinct types. The four scales do track four of the Big Five as continuous dimensions. — [McCrae & Costa 1989](https://doi.org/10.1111/j.1467-6494.1989.tb00759.x) [A]
- **MBTI type stability**: the claim that up to 50% change type within five weeks comes from Pittenger 1993, seen only second-hand. — [summary](https://teamtechnology.co.uk/myers-briggs-criticisms.html) [S]. The publisher side reports scale retest correlations of .81 to .86 over 6 to 15 weeks, N = 1,721. — [Myers & Briggs Foundation](https://www.myersbriggs.org/research-and-library/validity-reliability) [F]

### Inferences
- Both MBTI claims can be true. Continuous scores can be stable while letters flip for people near a cut-off. The flaw is the type label.
- A practice gain of .50 SD equals about 7.5 IQ-type points [calc]. An app that retests monthly would show "your reasoning is improving" purely from familiarity.
- If a reasoning check is offered, use a fresh OMIB set, say "practice raises this score", and report items solved, not an IQ or percentile.

### Gaps
- GPLv3 obligations when bundling OMIB items in an app were not assessed. Check before use.
- Whether the original CRT, Need for Cognition and AOT item wordings are free for app use was not confirmed.
- No Vietnamese validation of OMIB, CRT, NCS-6 or AOT was searched for in depth or found.

---

## 4. Is calibration a measurable, trainable reasoning skill, and could an app score "I will finish by Friday, 70%"?

### Takeaway
Scoring is legitimate and is the best "reasoning" measure this app can honestly own. Structured training improves forecasting by roughly 6 to 12%. Evidence that a simple score or feedback screen improves calibration is mixed, including a large null result. Scores need dozens to hundreds of resolved predictions before they mean much.

### Cited Findings
- **Training works in tournaments.** A module of up to one hour improved Brier scores by 10 to 11% (Year 1), 12% (Year 2), 6% (Year 3) and 7% (Year 4) over controls. The abstract says "6 to 11%", which does not match the 12% in the text. Yearly groups were about 97 to 205 per arm. Using comparison classes and base rates was the only taught principle significantly tied to accuracy. Participants were 83% male, mean age 41. — [Chang et al. 2016](https://doi.org/10.1017/s1930297500004599) [F]
- Training, teaming and tracking each improved calibration and resolution over two years. — [Mellers et al. 2014](https://doi.org/10.1177/0956797614524255) [A]
- Top forecasters stayed accurate across years, attributed to ability, skills, motivation **and** environment. — [Mellers et al. 2015](https://doi.org/10.1177/1745691615577794) [A]
- Over three years, overconfidence was only about 3%, and 1% with training plus teams. — [Moore et al. 2016](https://doi.org/10.1287/mnsc.2016.2525) [A]
- **Feedback can help, in a narrow way.** Performance feedback reduced overconfidence but did not improve the ability to tell likely from unlikely. Environmental feedback did the reverse and increased overconfidence. — [Stone & Opel 2000](https://doi.org/10.1006/obhd.2000.2910) [A]
- **Contradicting evidence.** Two experiments (N = 610 and N = 871) found **no** calibration improvement from trial-by-trial scores plus over/underconfidence summaries. — [Martin & Mandel 2024](https://doi.org/10.1002/ffo2.199) [A]
- Commercial training of 70 intelligence analysts improved calibration overall, but made already underconfident judgments more underconfident. The authors conclude it shifted people towards less confidence, not better self-monitoring. — [Kelly & Mandel 2024](https://doi.org/10.1002/acp.4236) [A]
- In a preregistered experiment (N = 300), only deliberately conservative AI probabilities improved people's later unaided calibration. Preprint, Nov 2026. — [Hegeman et al. 2026](https://arxiv.org/abs/2611.23618) [A]
- **How many predictions are needed.** Past performance became the dominant predictor of future accuracy after about 20 resolved questions, and clearly improved model fit after about 60. Raw Brier averages ignore question difficulty and timing. Reasoning tests also predicted accuracy. — [Himmelstein et al. 2021](https://doi.org/10.1017/s1930297500008597) [F]

**Task-duration predictions, the closest match to this app**
- People underestimate future durations partly because they misremember past ones. — [Roy et al. 2005](https://doi.org/10.1037/0033-2909.131.5.738) [A]
- Two field studies of duration feedback in academic work. In the first (N = 10, two weeks) tracking was too burdensome. In the second (N = 30, four weeks) people **felt** less biased, procrastinated less and reported more self-efficacy, but **objective** estimates did not improve. — [Ahmetoglu et al. 2025](https://doi.org/10.1145/3729176.3729182) [A]
- Three lab experiments (N = 200 total): duration feedback did not reduce bias. Earlier durations informed predictions only when the task was the same. — [Thomas & König 2018](https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2018.00760/full) [F]
- Self-reported time is unreliable: in a programming course, students reported a median 1.45 hours per actual hour. — [Hart et al. 2025](https://doi.org/10.1371/journal.pone.0330758) [A]
- **Decision journals:** no controlled study of the whole practice was found. What exists is practitioner advice, e.g. [Atlassian](https://www.atlassian.com/blog/productivity/decision-journal) [S].

### Inferences
- **Yes, an app can score "done by Friday, 70%".** Brier score = (probability − outcome)², where outcome is 1 or 0. A correct 70% scores .09, a miss scores .49. Always saying 50% scores .25.
- **Small samples mislead** [calc, simulating a perfectly calibrated person who uses 50 to 90%]:
  - 20 predictions: Brier can land anywhere from about .12 to .28 by luck. At 100 it is about .15 to .23.
  - If you hit 14 of 20 at "70%", the true rate could be 48 to 85%. At 100 predictions, about 60 to 78%.
  - Being overconfident by 10 points is detected 20% of the time with 20 predictions, 37% with 50, 62% with 100, 88% with 200.
- A sensible display rule: below about 20, show only a count; 20 to 60, "early signal" with a range; above that, a calibration chart. These cut-offs are my judgment, informed by the figures above.
- Finishing a task is partly under the person's control, and they choose which tasks to predict. This measures self-prediction, not general reasoning. It can be gamed with easy items, so do **not** award XP for a good Brier score.
- The most useful feedback is likely a base rate at the moment of estimating, e.g. "your last 9 'writing' tasks took 1.6 times your estimate". This follows from the comparison-class finding and the same-task finding, but is not directly proven.

### Gaps
- No controlled study found of ordinary people scoring their own everyday predictions over months.
- Sample sizes in Mellers et al. 2014 were not verified at source.
- Whether calibration on personal tasks transfers to other judgments is unknown.

---

## 5. Does brain training transfer, and which claims should an app avoid?

### Takeaway
People get better at the trained task and little else. Do not claim that using the app raises intelligence, memory or reasoning.

### Cited Findings
- A review of the studies cited by brain-training companies found extensive evidence of gains on trained tasks, less on closely related ones, and little on distant ones or everyday cognition. Many studies had major design flaws. — [Simons et al. 2016](https://doi.org/10.1177/1529100616661983) [A]
- Working-memory training: 87 publications, 145 comparisons. No convincing far transfer (reasoning, verbal ability, reading, arithmetic) against active controls. — [Melby-Lervåg et al. 2016](https://doi.org/10.1177/1745691616635612) [A]
- Lumosity paid $2 million in 2016 (a $50 million judgment was suspended). The FTC alleged unsupported claims about performance at work and school, delaying age-related decline, and reducing impairment. Future claims require competent and reliable scientific evidence. The FTC's Jessica Rich said Lumosity "simply did not have the science to back up its ads". — [FTC, 5 Jan 2016](https://www.ftc.gov/news-events/news/press-releases/2016/01/lumosity-pay-2-million-settle-ftc-deceptive-advertising-charges-its-brain-training-program) [F]

### Inferences
- Avoid: "boosts your IQ", "trains your brain", "your reasoning rose 12%", "scientifically measures your intelligence".
- Safe: "you made 64 predictions; the ones you called 70% came true 66% of the time".

### Gaps
- None material for this question.

---

## 6. How do skill models show evidence and uncertainty, and do they help?

### Takeaway
The transferable idea is to attach evidence to each skill claim and show how sure the system is. Learning benefits of showing learners their model are real in some studies and absent in others. Classic algorithms (knowledge tracing, Elo) need graded, repeated answers from many people, which this app does not have.

### Cited Findings
- **Open learner models, mixed effects**
  - 122 high-school students using skill diaries tied to such a model: no significant overall post-test difference. A borderline gain on practised problem types (p = .052, weaker after adjusting for pre-test, p = .10). None on transfer. Lower performers improved in both learning (p = .038) and self-assessment accuracy (p = .034). The abstract is rosier than the results section. — [Long & Aleven, Skill Diaries](https://www.cs.cmu.edu/~ylong/papers/SkillDiaries.pdf) [F]
  - A learning game with 159 pupils: no significant differences in learning, enjoyment or engagement between versions. Those who followed the model did better, but that is correlational. — [Hou et al. 2021](https://doi.org/10.1007/s40593-021-00250-6) [A]
  - A later study reports a positive main effect on learning. — [Long & Aleven 2017](https://doi.org/10.1007/s11257-016-9186-6) [S]
- **Showing uncertainty is possible but under-used.** A survey of 106 learner-facing visualisations mapped where uncertainty could be added. Effects on trust and decisions were left for future work. — [Demmans Epp & Bull 2015](https://doi.org/10.1109/tlt.2015.2411604) [A]
- **Letting the user dispute the model** is proposed as a way to keep it accurate and prompt reflection. — [Negotiated learner modelling](https://pmc.ncbi.nlm.nih.gov/articles/PMC6302918/) [S]
- **Elo in education** uses a step size that shrinks with more answers, U(n) = a/(1 + bn), so early estimates move fast and later ones settle. It needs **at least 100 students** to estimate item difficulty well. — [Pelánek 2016](https://www.fi.muni.cz/~xpelanek/publications/CAE-elo.pdf) [F]
- **Bayesian knowledge tracing** models acquisition of procedural knowledge. — [Corbett & Anderson 1995](https://doi.org/10.1007/bf01099821) [record only, not read]
- **Evidence-centred design** starts from the claim to be made about a person, then asks what evidence would justify it. — [Zieky 2014](https://doi.org/10.1016/j.pse.2014.11.003) [A]
- **Open Badges 3.0** (final release; document dated 29 June 2026) defines evidence as information supporting a claim, such as a link to something the learner made, and separates a skill *claim* from an *assertion* with a result. — [1EdTech specification](https://www.imsglobal.org/spec/ob/v3p0/) [F]
- **Skills decay.** 189 data points from 53 articles: loss grew from about d = -0.01 right after training to d = -1.4 after more than a year without use. Cognitive and accuracy-based tasks decayed more than physical and speed-based ones. — [Arthur et al. 1998](https://doi.org/10.1207/s15327043hup1101_3) [A]

### Inferences
- One user cannot calibrate task difficulty in an Elo sense (the method wants 100+ people per item). A skill "rating" of 1,640 would be false precision.
- Knowledge tracing needs repeated right/wrong outcomes per skill. A completed task is not a correct answer.
- What does fit: each skill shows (a) a count of finished pieces of evidence with links, (b) date last used, (c) hardest thing done, (d) an evidence-strength word such as "thin", "some", "solid", and (e) an edit or dispute button.
- Show decay as "last used 7 months ago", not as lost points. This also respects a no-penalty rule. Arthur's figures concern trained tasks and should not be turned into a personal decay percentage.
- XP measures activity. Keep it visibly separate from any skill claim.

### Gaps
- No good evidence found on how uncertainty displays affect learner motivation.
- No evidence found on open learner models for single adults outside courses.

---

## 7. What are the psychological risks of showing a number or label for intelligence?

### Takeaway
The best-supported risks are that ability labels change self-belief whether or not they are true, and that feedback aimed at the self works less well than feedback aimed at the task. The popular "praise effort, not ability" and growth-mindset stories are weaker than commonly told, so do not build the case on them.

### Cited Findings
- **Fake IQ feedback changes people.** N = 364, told their IQ was above or below average. Positive feedback raised self-assessed intelligence and feelings of uniqueness. Negative feedback lowered both self-assessed intelligence and state narcissism. No effect sizes on the page read. — [Zajenkowski & Gignac 2021](https://ideas.repec.org/a/eee/intell/v89y2021ics0160289621000799.html) [A]
- **A label can act on its own.** People randomly told they had a high-risk or protective gene version changed in the direction of the label, regardless of their real gene. N = 116 (exercise) and N = 107 (fullness). For some outcomes the label mattered more than the gene. Those told "high risk" ran about 22 seconds less. This is about genetics, not intelligence. — [Turnwald et al. 2018](https://pmc.ncbi.nlm.nih.gov/articles/PMC6874306/) [F]
- **Feedback can backfire.** 607 effect sizes, 23,663 observations: average gain d = .41, but over a third of interventions **reduced** performance. Effectiveness falls as attention moves from the task to the self. — [Kluger & DeNisi 1996](https://doi.org/10.1037/0033-2909.119.2.254) [A]
- **Self-fulfilling prophecies are usually small.** In classrooms they are real but typically small and tend to fade. Whether they affect intelligence is unclear. — [Jussim & Harber 2005](https://doi.org/10.1207/s15327957pspr0902_3) [A]
- **Praise for ability.** Six studies with fifth graders: after failure, those praised for intelligence persisted less, enjoyed less and performed worse than those praised for effort. — [Mueller & Dweck 1998](https://doi.org/10.1037/0022-3514.75.1.33) [A]
  - Contradicted by a close replication with 624 Chinese children: one marginal effect (p = .049), none on 8 motivation measures, and nulls in two further studies. — [Li & Bates 2019](https://doi.org/10.1037/xge0000669) [A]. The original camp disputes its validity as a replication ([Dweck & Yeager, via secondary summary](https://www.progressfocused.com/2020/09/growth-mindset-debunked-not-so-much.html) [S]).
  - A 2026 preprint meta-analysis (41 cohorts, N = 5,088) found an immediate benefit after staged failure (g = .68, about .26 after bias adjustment), driven by **harm from person praise** and not by gains from process praise over neutral feedback (g = .11, not significant). Not peer reviewed. — [Kuznetsov 2026](https://doi.org/10.21203/rs.3.rs-11795652/v1) [A]
- **Growth mindset interventions**
  - Weak overall: 43 effect sizes, N = 57,155. — [Sisk et al. 2018](https://doi.org/10.1177/0956797617739704) [A]
  - d = .05, not significant after bias correction, and d = .02 in the best studies. — [Macnamara & Burgoyne 2023](https://doi.org/10.1037/bul0000352) [A]
  - A rival meta-analysis found d = .14 for achievement in targeted groups and d = .32 for mental health, with wide variation. — [Burnette et al. 2023](https://doi.org/10.1037/bul0000368) [A]
- **Barnum/Forer effect.** 39 students rated an identical generic profile 4.30 out of 5 for personal accuracy. Ratings rise when the text is positive, seems personalised, or comes from an authority. — [Wikipedia on Forer](https://en.wikipedia.org/wiki/Barnum_effect) [F of secondary]; original: [Forer 1949](https://doi.org/10.1037/h0059240) [not read]
- **Barnum with AI.** Two studies, 238 participants: positive predictions were rated more valid, personal, reliable and useful than negative ones, in a comparison that included AI, astrology and personality sources. Master's thesis. — [Lee 2024](https://arxiv.org/abs/2409.15328) [A]

### Inferences
- An AI-written profile meets all three Barnum conditions at once: flattering, seemingly personal, seemingly expert. "It feels accurate" is therefore not evidence of accuracy.
- The strongest argument against an "Intelligence: 87" stat is not harm to motivation. It is that the number would be made up, and the person would still believe it.
- Honest risk level: for a healthy adult using a private app, serious harm is unlikely but the evidence is thin. The likelier harms are quiet: anchoring on a false number, avoiding hard tasks to protect it, and gaming it.

### Gaps
- No randomised study found of adults given a real IQ-type number and followed for anxiety or well-being over time.
- No direct test of the Barnum effect on LLM-written profiles built from a person's own data.

---

## 8. How bad are flattery and invention in AI-written personal assessments, and what reduces them?

### Takeaway
Both are well documented, including in 2026 models. Asking for evidence helps but does not fix it. The safest pattern is for the app to compute the facts and the AI only to phrase them, with each sentence linked to its source.

### Cited Findings
- **Flattery is common.** Across 11 models, AI affirmed users' actions 49% more than humans did. In three preregistered experiments (N = 2,405), one sycophantic exchange increased conviction of being right. Users trusted and preferred those models. — [Cheng et al. 2026, Science](https://doi.org/10.1126/science.aec8352) [A]
- **It inflates self-image.** Seven studies, N = 7,227: sycophantic chatbots increased certainty and made people more likely to see themselves as better than average, **including on intelligence**. People rated the flattering bot as less biased. Preprint. — [Rathje et al. 2026](https://doi.org/10.31234/osf.io/vmyek_v3) [A]
  - Partly contradicted: another 2026 preprint reportedly found no general better-than-average effect, only a marginal one relative to people they know. — [Ibrahim et al. 2026](https://arxiv.org/abs/2605.07912) [S for this result; abstract opened, does not mention it]
- **AI invents user traits.** 12 models, 143,616 claims about users: 35 to 49% went beyond the evidence (mean 41.6%), mostly fabrication (31.1%) and the rest stereotype. Recommendation letters had the largest fabricated share (40.4%). Going from three to eight relevant facts cut it from 42.8% to 27.3%. Unsupported traits then entered memory and piled up. The personas were synthetic. Accepted at AAAI 2027. — [Sun et al. 2026](https://arxiv.org/html/2608.04570) [F]
- **AI invents causes for personal data.** 14,922 explanations of unusual days: 30 to 39% of causal-overreach checks were flagged. Stricter prompts cut overall overreach by about 36 to 42%, less for overconfident wording. More data did not reliably help. — [Zhu et al. 2026](https://arxiv.org/html/2605.08590) [F]
- **Citations alone are not proof.** In four AI search engines (2023), only 51.5% of sentences were fully supported and 74.5% of citations supported their sentence. Older systems. — [Liu et al. 2023](https://doi.org/10.18653/v1/2023.findings-emnlp.467) [A]
- **Recommended fixes** from the sensor-data paper: separate observed, missing, weakly suggested and cannot-be-concluded; check claims after generation; let users contest and annotate; do not rely on prompt wording alone. — [Zhu et al. 2026](https://arxiv.org/html/2605.08590) [F]. The profile paper proposes storing the source of each attribute and keeping inferences apart from stated facts (not tested). — [Sun et al. 2026](https://arxiv.org/html/2608.04570) [F]

### Inferences
Mitigations that follow from this evidence (the combination itself is untested):
1. The app calculates every number. The AI never produces a score.
2. Each AI sentence must link to specific tasks or notes. If the link does not resolve, drop the sentence.
3. Never feed an earlier AI-written trait back in as a fact.
4. Restrict the AI to behaviour ("you finished 5 of 6 writing tasks before noon"), never traits ("you are a deep thinker").
5. Ask for one piece of counter-evidence per pattern.
6. Barnum check: would this sentence fit most people? If so, remove it.
7. Give every statement three buttons: correct, wrong, hide.

### Gaps
- No study found testing whether evidence links reduce over-belief in AI-written self-profiles.

---

## 9. Which self-insights do people find useful?

### Takeaway
People value concrete patterns from their own history: comparisons over time, trends, links between contexts and outcomes, and plain summaries. Whether such insight changes behaviour is promising but unproven.

### Cited Findings
- 30 Quantified Self talks yielded eight insight types: detail, self-reflection, trend, comparison, correlation, data summary, distribution, outlier. — [Choe et al. 2015](https://doi.org/10.1109/mcg.2015.51) [A]
- A 90-day trial with 60 people showed statistically significant links in plain sentences such as "You are happier on days when you sleep more." Patterns were highly individual, and users reported better self-understanding and focused behaviour changes. — [Bentley et al. 2013](https://doi.org/10.1145/2503823) [A]
- A critical review screened 6,568 records and found only 24 studies that cleanly tested the self-improvement idea. Many reported actionable insights, but methods were weak. — [Kersten-van Dijk et al. 2017](https://doi.org/10.1080/07370024.2016.1276456) [A]
- Duration feedback left objective accuracy unchanged but improved perceived realism, procrastination and self-efficacy (N = 30). — [Ahmetoglu et al. 2025](https://doi.org/10.1145/3729176.3729182) [A]

### Inferences
Good candidates given this app's data, each compared only with the person's own past:
- Estimate vs actual by task type ("design tasks run 1.5 times your estimate, 12 tasks")
- When work gets finished (time of day, day of week)
- Which projects moved, stalled or came back
- Skills used this quarter vs last, with links to the work
- Forgotten wins: finished items with result notes, resurfaced at review time

Risk: testing many correlations on one person throws up false ones. Require a minimum count, show the count, and word it as "happened together", not "because".

### Gaps
- The frequency of each insight type and the 2017 Choe reflection study's results were not retrieved (PDF returned an error).

---

## 10. Overall risk assessment

This section is judgment based on the evidence above.

| Feature | Validity | Risk if shown | Verdict |
|---|---|---|---|
| AI-guessed IQ or "reasoning" score from app data | None demonstrated | High: false number, readily believed | Do not build |
| AI personality or "thinker type" label | Weak (r about .25 to .3 at best) | High: Barnum plus flattery | Do not build |
| Reasoning mini-test, fresh items | Moderate for that test on that day | Medium: practice gains look like growth | Optional, heavily captioned |
| Thinking-style questionnaire | Decent reliability, self-report only | Low to medium | Fine as "how you see yourself" |
| Personal forecast record | High for what it measures, once n is large | Low | Best candidate |
| Estimate vs actual time | High if time is really tracked | Low | Strong candidate |
| Skill card with evidence and last-used date | High as a record | Low | Strong candidate |

**How it can still feel like a game card.** Use stats that are literally true counts or records: *Forecaster* (64 predictions, range shown), *Estimator* (1.4 times estimate, improving or not), *Finisher* (projects closed), *Explorer* (new skills tried), *Evidence* (items with proof). Empty slots should say "not enough data yet: 12 of 20", which works as a quest rather than a verdict. These names are illustrations only.

---

## Final lists

### Defensible to show
- Counts and records: tasks and projects finished, result notes, streaks, dates.
- Estimated vs actual duration by task type, with number of tasks, where time was really tracked.
- Forecast record: number of predictions, hit rate per confidence level, with a range.
- Skill evidence: linked work, hardest example, last used.
- Plain patterns in the person's own data, with counts and no causal wording.
- The person's own statements about themselves, marked as self-described.
- "Not enough data yet."

### Defensible only with caveats
- **Brier score or calibration label:** only after about 20 resolved predictions as an early signal, better at 60 to 100+. State that it covers predictions about their own tasks, not general intelligence.
- **"Your calibration is improving":** only when the change exceeds chance. Do not promise the feature causes it.
- **Reasoning mini-tests (OMIB items):** report items solved on a date. Say that practice raises scores and there are no population norms. No IQ, no percentile. Check GPLv3 first.
- **Need for Cognition, open-minded thinking, IPIP Big Five:** as self-description on a continuous scale, retaken rarely, never as ability. Vietnamese wording is not validated for this use.
- **Skill level words** (beginner to strong): only with visible evidence, an evidence-strength marker, and a user override.
- **AI-written summaries:** behaviour only, each sentence linked to source items, with correct/wrong/hide buttons.
- **AI-suggested strengths:** phrase as a question for the user to confirm, with counter-evidence.

### Do not show
- IQ, "intelligence", "reasoning power" or "brain level" numbers inferred from app activity, notes or chat.
- Percentiles or comparisons with other people (there is no comparison sample).
- MBTI types or any fixed "thinker type".
- Predictions of potential or limits ("you could reach...", "you are not suited to...").
- Repeated-test gains presented as growing intelligence.
- Claims that the app trains the brain or raises IQ, memory or reasoning.
- XP or level presented as a measure of ability.
- Diagnosis-like inferences (ADHD, anxiety, depression, burnout).
- Dunning-Kruger-style labels.
- ICAR items (licence bars self-testing), and HEXACO unless the authors give permission.
- Any AI statement about the person with no traceable evidence.
