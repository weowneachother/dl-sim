# Samoa — data for calibrating the simulation

> Compiled on 2026-10-04. Amounts in **WST (tala)**, fiscal year 2023/24 (July–June) unless stated otherwise. Exchange rate: **1 USD = 2.76 WST** (IMF CR 25/32, FY2023/24 average). **[EST]** marks a derived (unpublished) estimate and **[NOT FOUND]** a missing figure. The model parameters are in `samoa.json` and `scenarios/samoa.toml`.

## Sources

| Key | Document | URL |
|---|---|---|
| CENSO21 | Population and Housing Census 2021, Factsheet and Final Report (SBS, 2022) | https://sbs.gov.ws/documents/census/2021/Factsheet-Samoa-PHC2021SBS_21112022_v4FINAL.pdf · https://sbs.gov.ws/documents/census/2021/Census-2021-Final-Report_221122_051222.pdf |
| HIES23 | Household Income and Expenditure Survey 2023, final report (SBS) | https://www.sbs.gov.ws/documents/economics/hies2023/Samoa_2023_HIES_Report_Final.pdf |
| POB23 | Monetary Poverty Report 2023 (SBS/WB) | https://www.sbs.gov.ws/documents/social/mpi/Monetary-poverty-report2023.pdf |
| POB22 | Hardship & Poverty Report 2022, based on HIES 2018 (SBS) | https://sbs.gov.ws/hies-and-poverty/ |
| BMPOB | World Bank, Samoa Poverty Brief | https://documents1.worldbank.org/curated/en/099734001132520492/pdf/IDU-0aab9b35-bdc9-4e60-bbb4-a67471ae24f4.pdf |
| FMI25 | IMF Article IV 2024, Country Report 25/32 (published 2025) | https://www.imf.org/-/media/files/publications/cr/2025/english/1wsmea2025001-print-pdf.pdf · https://www.elibrary.imf.org/view/journals/002/2025/032/article-A001-en.xml |
| FMISI | IMF Selected Issues, Country Report 25/33 (remittances; data from the Central Bank of Samoa) | https://www.imf.org/-/media/files/publications/cr/2025/english/1wsmea2025002-print-pdf.pdf |
| EMP24 | SBS Employment Statistics, June 2024 quarter (SNPF records) | https://www.sbs.gov.ws/documents/Employment_Report/2024/june/Employment-Report_June-2024-Quarter.pdf |
| PSC24 | Public Service Commission, Annual Report FY2023-24 | https://www.psc.gov.ws/wp-content/uploads/2026/04/PSC-Annual-Report-FY2023-2024_English.Final_.pdf |
| MPE24 | Ministry of Public Enterprises, Annual Report 2024 (and 2022-23) | https://www.mpe.gov.ws/wp-content/uploads/2025/07/MPE-AR-2024Eng.pdf · https://www.mpe.gov.ws/wp-content/uploads/2024/09/Annual-Report-2022-2023_.pdf |
| TUR24 | SBS International Arrival Statistics, annual 2024 | https://www.sbs.gov.ws/documents/social/International_Arrival_Statistics/2024/Annual_24.pdf |

Pacific Data Hub / SPC returned 403. The IMF PDFs were downloaded and extracted with `pdftotext`.

## 1. Population

**CENSO21 (November 2021):**
- Total population **205,557**, growing 0.9%/year since 2016. 204,636 live in private households.
- By age: 0–14 years 79,079; 15–64 years 114,929; 65 or over 11,373.
- Population aged 15 or over: **126,302**, so `adults_share` = **0.614**.

**HIES23:** 209,184 people in households.

## 2. Households

- CENSO21: **31,137** private households, with mean size **6.6**.
- HIES23: 32,040 households, with mean size 6.5.
- CENSO21: 3,221 households (11.8%) have seasonal workers in Australia or New Zealand (RSE/PALM).

## 3. GDP

**FMI25:**
- Nominal GDP FY2023/24: **2,943M WST**. FY2022/23: 2,562M.
- Real growth 9.4% (tourism rebound and CHOGM 2024).
- GDP per capita ≈ USD 5,070.

**External weights (FY2023/24, % of GDP):**
- Tourism 21.0%.
- Net private transfers 26.4%.
- Goods imports 41.3%.

## 4. Government: revenue and spending

**FMI25 Table 3a, FY2023/24, WST millions:**

| Item | WST M | Detail |
|---|---|---|
| **Total revenue** | **1,060** | |
| Taxes | 779 | income 178, VAT (VAGST) 316, excises 179, trade 87 |
| Grants | 181 | |
| Other | 100 | includes fishing licences, not broken out |
| **Total spending** | **763** | |
| Compensation of employees | 295 | |
| Goods and services | 208 | |
| Transfers to extrabudgetary units | 186 | |
| Social benefits | 35 | universal old-age pension |
| Subsidies | 10 | |
| Investment | 8 | |

- Balance: surplus of 297M.
- Public debt: 27.7% of GDP.
- Samoa has no .tv-style domain and no trust fund that distributes to the budget. Fishing licences are minor: `fishing` = 1M **[EST]**.

## 5. Employment and wages

**Labour force (CENSO21, aged 15 or over):**
- Labour force 54,865 (43.4%): employed 48,335, unemployed 6,530 (11.9%).
- Main activity:
  - Employees 25,849.
  - Employers 540.
  - Self-employed 3,070.
  - Family farm work 17,437.
  - Domestic duties 48,471.
- By industry:
  - Agriculture and fishing 17,066.
  - Trade 5,524.
  - Public administration 4,706.
  - Education 2,987.
  - Manufacturing 2,483.
  - Transport 2,154.
  - Construction 1,924.
  - Accommodation and food 1,877.

**HIES23 (main activity, aged 15 or over):** employee 35,307; primary activity 31,840; own business 7,721.

**Formal employment (EMP24, SNPF contributors):**
- FY2023/24: **25,964** employees and wages of **669.1M**, with a mean of **25,771/year**.
- June 2024: 26,116 employees.
- By industry:
  - Public administration 26.4% (≈ 6,895).
  - Trade 16.0%.
  - Other services 11.2%.
  - Secondary 8.9%.
  - Transport 6.5%.
  - Personal services 5.4%.
  - Education 5.4%.
  - Accommodation 5.3%.
  - Primary 0.6%.
- Mean quarterly wage:
  - Communications 17,188; water 15,892; electricity 14,123; finance 12,102.
  - Public administration (men) 7,032, i.e. ≈ 28k/year.
  - Trade (men) 4,745.
  - Education ≈ 3,000; other services 3,000–3,600.

**Public sector:**
- PSC24: 20 ministries with **5,523** filled positions out of 6,214 approved (MESC 2,010 and MOH 1,410 approved).
- Government employment in the model: **8,000** **[EST]**.
  - SNPF public administration ≈ 6,895, plus ≈ 1,100 public teachers and health staff classified under other industries.
  - Consistent with PSC plus police and constitutional bodies.
- Mean public wage: ≈ **33,500** **[EST]**, from 295M of compensation of employees / 1.10 (SNPF employer contribution) / 8,000.
- Public enterprises: ≈ 3,000 employees **[EST]**; there is no published total.

**Private employment in the model:** ≈ **27,000** **[EST]**, from SNPF formal employees minus public ones, plus ≈ 9,000 informal employees, checked against the 35,307 in HIES23.

**Mean private wage: [NOT FOUND]** separately. HIES23 gives 1,192.9M of compensation of employees (all jobs, includes informal workers and payments in kind), 1.8 times the SNPF payroll.

## 6. Income distribution (HIES)

**HIES23, Tables 4, 5 and 66–70:**
- Total household income **2,030.46M/year**.
- Per household: mean **63,373** (urban 79,159, rural 59,817).
- Per capita: **9,707**.

| Component | WST M |
|---|---|
| Compensation of employees | 1,192.9 |
| Agriculture, fishing and handicrafts | 304.9 |
| Cash remittances | 172.1 |
| Gifts received | 138.7 |
| Imputed rent | 174.8 |
| Own production consumed | 95.8 (within the items above) |
| Property | 33.2 |
| Transfers (pensions) | 28.1 |
| Casual | 24.4 |
| Intermediate expenditure | −39.2 |

**Gini (HIES23 Table 12):**
- Per capita income **0.488**: urban 0.501, rural 0.473. **This is the target without DL.**
- Per capita expenditure: 0.394.

**Other Gini and poverty measures:**
- POB23: consumption Gini 34.2 [33.1–35.3]; the richest 10% have 27.3% of consumption and the poorest 10% have 3.2%; poverty 15.2%.
- BMPOB: Gini 38.7 (2013); poverty 21.9% (2018).
- POB22 (HIES 2018): household Gini 0.58. Not comparable (different unit); discarded.
  - Income composition 2018: wages 48.2%, own production 13.5%, remittances 7.5%, commercial agriculture 4.6%.

**Per capita income deciles [EST]:**
- HIES23 does not publish income deciles.
- A lognormal with σ = 0.927 was fitted to the Gini of 0.488, which gives L(0.2)=0.038, L(0.5)=0.177, L(0.8)=0.466.

| Decile | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Share | 1.4% | 2.5% | 3.5% | 4.6% | 5.8% | 7.3% | 9.3% | 12.2% | 17.3% | 36.2% |

## 7. Household expenditure

**HIES23 Table 9:**
- Total expenditure **1,962.7M/year**; per household 61,257.
- Includes 275.1M of cash transfers to the church and to *fa'alavelave* (ceremonial obligations) and 39.2M of intermediate expenditure.

| COICOP | WST M | % of total |
|---|---|---|
| Food | 565.1 | 28.8% |
| Housing and utilities (includes imputed rent ≈ 174.8) | 261.5 | 13.3% |
| Restaurants and hotels | 234.7 | 12.0% |
| Transport | 212.7 | 10.8% |
| Alcohol and tobacco | 66.8 | 3.4% |
| Miscellaneous | 65.1 | 3.3% |
| Clothing | 61.2 | 3.1% |
| Furnishings | 60.2 | 3.1% |
| Communications | 53.9 | 2.7% |
| Recreation | 31.3 | 1.6% |
| Education | 25.9 | 1.3% |
| Health | 9.9 | 0.5% |
| Transfers (church, fa'alavelave) | 275.1 | 14.0% |

**Consumption expenditure:** ≈ 1,648M, or **1,473M** excluding imputed rent.

**`spend_share` by sector [EST]**, reassigned over the 1,473M:

| Sector | `spend_share` | What it includes |
|---|---|---|
| comercio | 0.48 | 75% of food, alcohol, clothing, furniture, fuel and vehicles |
| turismo_hoteles | 0.15 | restaurants and hotels; includes catering for ceremonies |
| servicios | 0.10 | communications, education, health, miscellaneous |
| agricultura_pesca | 0.09 | ≈ 25% of food: fresh market produce |
| transporte | 0.08 | fares, freight |
| empresas_publicas | 0.06 | electricity and water, ≈ 86.7M of housing excluding imputed rent |
| construccion | 0.02 | |
| manufactura | 0.02 | |

**Imported fraction:** **[NOT FOUND]**. ≈ 0.6 **[EST]** is used, with goods imports of USD 441.1M = 41% of GDP and goods exports of USD 37.9M (FMI25).

## 8. Remittances

**Balance of payments (FMISI, CBS data, FY2023/24):**
- Total remittances **877.0M**, of which **696.6M** go to households.
- By origin: New Zealand 334M (15% of GDP), Australia 299M (13%).
- Weight in GDP: ≈ 25% before the pandemic and ≈ 35% in 2022.
- FMI25: net private transfers USD 282M (26.4% of GDP).

**HIES23:**
- Cash remittances 172.1M plus gifts received 138.7M = **310.8M**.
- They are received by **28,848** households (Table 51), i.e. **0.89** of 32,040. The press release says "more than 80%".

**In the model:** `remittances` = **310.8M**, the HIES value, for consistency with the HIES Gini and its total income.
- With 696.6M (BoP) mean per capita income rises ≈ 25% and the Gini barely changes (smoke: 0.447 vs 0.449).
- The gap between the two sources is the usual survey under-reporting.

## 9. Tourism and foreign trade

**Tourism receipts (FMI25 Table 2):** FY2023/24 **USD 224.4M**, ≈ **619M WST** (21.0% of GDP).

**Arrivals (TUR24):**
- 179,590 visitors in 2024 and 174,967 in 2023.
- Accommodation: 35.8% in hotels, 56.7% with family (VFR diaspora).

**How it enters the model:**
- The schema has no tourism field, so it is mapped to `ext.dottv` = 619M, with a comment in the toml.
- Like the government's other external revenue, it is only a label on an edge to the government: **tourist spending does not reach the sales of `turismo_hoteles`**.
- That sector sells only to households (HIES spending on restaurants and hotels) and to the government.
- This is a known limitation: hotel profit that comes from tourism is not in the simulated distribution.

## 10. Firms

**Public bodies (MPE24): 27.**
- 15 *public trading bodies*, with revenue of 397.8M in 2024:
  - DBS, EPC (electricity), PAL (Polynesian Airlines), PTO, SAA (airports), SHC, SIFA, SLC, SPA (ports), SPL, SSC (shipping), SSS, STEC, SWA (water), UTOS.
- 2 mutual: SLAC and SNPF.
- 10 public beneficial: NKFS, NUS, SFESA, SQA, SROS, SSFA, STA, LTA, ACC, GCA.

**Private:**
- Number of registered companies: **[NOT FOUND]**. There is no public count of the registry.
- CENSO21: 540 employers and 3,070 self-employed workers.
- The `count` values by sector in the toml are **[EST]**:

| Sector | `count` |
|---|---|
| comercio | 2,000 (village *faleoloa* and Apia supermarkets) |
| agricultura_pesca | 1,500 |
| servicios | 600 |
| transporte | 400 |
| turismo_hoteles | 250 |
| construccion | 150 |
| manufactura | 100 |
| empresas_publicas | 27 |

## 11. Subsistence production

**HIES23:**
- Own production consumed: **95.8M** (4.7% of income); 71% of households have some.
- Per person: 95.8M / 209,184 = **458 WST**, which is `subsistence_per_capita`.
- Imputed rent: 174.8M / 209,184 = **836 WST** per person, which is `imputed_rent_per_capita`.
- Agricultural, fishing and handicraft income (includes sales): 304.9M.

## 12. Calibration and smoke run

**Test run:**
- Temporary copy of the toml at scale 0.05 and 60 days (1,557 households, 6,311 adults, 252 firms), seed 7.
- Command: `target/release/economia samoa_smoke.toml`, run outside `scenarios/`.

**First version:** default `wage_sigma` 0.4, `owner_pool` 0.06, margins 0.12–0.4 and private wages according to SNPF.
- Base Gini **0.396**, against the target of 0.488.
- Mean per capita income 7,504, against 9,707 in the HIES.

**Adjustments [EST], tested one by one:**
- `wage_sigma` = 1.0 in all sectors and 0.6 in the government.
  - It represents the formal/informal mix within each sector; SNPF shows quarterly wages from 3k to 17k depending on the industry.
  - This alone takes the Gini to ≈ 0.42–0.45.
- `owner_pool` = 0.02.
  - Based on employers plus self-employed in CENSO21 (2.9% of 15+).
  - It concentrates ownership of the firms.
- Private wages ×1.4 over the SNPF guess, to bring the wage bill closer to HIES compensation of employees (1,192.9M against 669.1M SNPF).
- Margins ×1.5:
  - comercio 0.18, servicios 0.30, agricultura_pesca 0.60.
  - turismo_hoteles, construccion, transporte and manufactura 0.22.
  - empresas_publicas 0.15.

**Final smoke-run result:**
- Base Gini **0.490**, against the target of 0.488.
- Mean per capita income 8,907, against 9,707 in the HIES (−8%).
- Shares: poorest 20% 4.9% (lognormal EST 3.8%); richest 10% 40.3% (EST 36.2%).
- Gini with DL (x_min 0.01, x_ag 0.005): 0.368.

## Gaps and caveats

**Missing data:**
- Number of private firms by sector.
- Employees of public enterprises.
- Mean private wage.
- Imported fraction of consumption.
- Fishing licences. All of these remain **[EST]**.

**Sources that do not match:**
- Remittances: the BoP (696.6M to households) is double the HIES (310.8M). The model uses the HIES.
- Labour income: the HIES (1,193M) is almost double the SNPF payroll (669M). The model sits at an intermediate point.

**Model limitation:** tourism (619M) does not enter as demand for hotels; it is mapped to `dottv` only as a label.

**Alternative Ginis:** the consumption Gini (0.342) is much lower than the income one (0.488). The target uses the income Gini because that is what the simulation measures.
