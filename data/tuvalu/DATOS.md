# Tuvalu — data for calibrating the simulation

> Compiled on 2026-10-04. Amounts in AUD (the local currency) unless stated otherwise. **[EST]** marks a derived (unpublished) estimate and **[NOT FOUND]** a missing figure. The model parameters are in `tuvalu.json`.

## Sources

| Key | Document | URL |
|---|---|---|
| CENSO22 | Population and Housing Census 2022, report (CSD, 2023-24) | https://stats.gov.tv/download/85/population-and-housing-census/1836/tuvalu_2022_census_report.pdf |
| HIES22 | Household Income and Expenditure Survey 2022 (SPC/CSD, 2024) | https://stats.gov.tv/download/86/household-income-and-expenditure-survey-hies/1652/tuvalu_2022_hies_report.pdf |
| HIES16 | HIES 2015/16 (CSD/SPC, 2018) | https://finance.gov.tv/wp-content/uploads/2022/05/HIES-2016-Report.pdf |
| PIB24 | Tuvalu GDP 2024 (CSD, 31 Oct 2025), report and tables | https://stats.gov.tv/download/70/national-accounts/1948/gdp-tables-2024.xlsx · https://stats.gov.tv/news/tuvalu-gdp-2024/ |
| FMI25 | IMF Article IV 2025, Country Report 25/257 (copy hosted by the ADB) | https://www.adb.org/sites/default/files/linked-documents/58548-001-imf.pdf · official page: https://www.imf.org/en/Publications/CR/Issues/2025/09/12/Tuvalu-2025-Article-IV-Consultation-Press-Release-Staff-Report-and-Statement-by-the-570252 |
| PRES25 | National Budget 2024-2025 (Min. of Finance) | https://finance.gov.tv/wp-content/uploads/2024/07/National-Budget-2024-2025.pdf |
| NOM26 | Nominal Roll 2025-2026 (Min. of Finance) | https://finance.gov.tv/wp-content/uploads/2025/07/2025-2026-Nominal-Roll.pdf |
| FRR25 | Fiscal Risk Report 2025 (Min. of Finance) | https://finance.gov.tv/wp-content/uploads/2025/04/2025-FISCAL-RISK-REPORT.pdf |
| BMPOB | World Bank, Tuvalu Poverty Brief (Oct 2024) | https://documents1.worldbank.org/curated/en/099710201132510971/pdf/IDU11fef57d11654c14c2119d901b3b2ac18af91.pdf |

The Pacific Data Hub (pacificdata.org) returned 403 and could not be consulted. The WB WDI figures were not downloaded separately, because the official GDP (CSD) and the balance of payments (IMF) are more recent.

## 1. Population

**Totals (CENSO22, 2022):**
- Resident population: **10,632** people.
- Enumerated: 10,643 (5,507 men, 5,136 women).
- Earlier censuses: 10,640 (2012) and 10,507 (2017).
- FMI25 estimates **9,853** for 2024 and notes that emigration is causing labour shortages.

**By island (residents, CENSO22, 2022):**

| Island | People | Households |
|---|---|---|
| Funafuti (capital) | 6,602 | 980 |
| Vaitupu | 1,007 | 203 |
| Nanumea | 610 | 126 |
| Nukufetau | 581 | 107 |
| Niutao | 550 | 122 |
| Nui | 514 | 106 |
| Nanumaga | 391 | 86 |
| Nukulaelae | 341 | 61 |
| Niulakita | 36 | 8 |
| **Total** | **10,632** | **1,799** |

The outer islands add up to 4,030 people and 819 households.

**Age structure (CENSO22):**
- 0–14 years: 34%.
- 15–59 years: 56%.
- 60 years or over: 10%.
- Median: 24 years.

## 2. Households

**CENSO22 (2022):**
- **1,799** households.
- Mean size **6.0** people: Funafuti 6.8, outer islands 5.1.

**HIES22 (2022):**
- 1,799 households, de jure population 10,941.
- Mean size 6.1: urban 6.9, rural 5.1.

**HIES16:** 1,872 households (870 urban, 1,002 rural).

## 3. GDP

**Source PIB24, AUD millions, current prices:**

| Year | 2016 | 2019 | 2022 | 2023 | 2024 |
|---|---|---|---|---|---|
| Nominal GDP | 55.6 | 77.4 | 78.1 | 76.1 | **85.5** |

**2024:**
- Real GDP: 60.7M AUD at 2016 prices, with growth of **+3.1%**.
- GDP per capita: **AUD 8,680** (FMI25, 2024).
- With the census as denominator it comes to ≈ 8,040 **[EST]**.
- GDP in USD: ≈ **USD 56M** **[EST]**, converting 85.5M AUD at the 2024 average of ≈ 0.66 USD/AUD. This is not a WDI figure.
- Inflation (CPI): 1.2% (FMI25).

**By sector (PIB24, 2024, AUD millions, current prices):**

| Sector | AUD M | Notes |
|---|---|---|
| Public administration | 20.1 | |
| Trade | 10.9 | |
| Construction | 8.3 | |
| Education | 7.5 | |
| Finance | 6.7 | |
| Agriculture, livestock and fishing | 6.6 | crops 2.1, livestock 2.5, fishing 2.0 |
| Health | 6.2 | |
| Real estate | 5.7 | 5.2 is imputed owner-occupied housing |
| Transport | 3.6 | |
| Hotels and restaurants | 2.1 | |
| Manufacturing | 1.4 | |
| Arts | 1.3 | |
| Communications | 1.0 | |
| Professional services | 0.8 | |
| Electricity and water | −2.0 | negative |
| FISIM | −1.1 | financial intermediation services indirectly measured |
| Net taxes | 6.4 | |

**Real composition 2024:**
- Primary 7.4%.
- Industry 10.7%.
- Services 74.6%.
- Taxes 7.2%.

**By institutional sector (2024, AUD millions):**
- Government (non-market): 35.8.
- Private market sector: 21.6.
- Informal households: 12.8 (≈15% of GDP).
- Public enterprises: 8.6.

Government and public enterprises together make up ≈ half of GDP.

## 4. Government: revenue and spending

**2024 outturn (FMI25, GFS classification, AUD millions):**

| Item | AUD M | Detail |
|---|---|---|
| **Total revenue** | **94.2** | |
| Fishing licences | 38.1 | 44.6% of GDP in the BoP as primary income |
| .tv domain | 11.2 | |
| Grants | 23.8 | |
| Taxes | 14.5 | personal income 4.4, company income 3.1, consumption tax (TCT) 4.5, rest customs and other |
| Other | ≈ 6.6 | **[EST]**, residual |
| **Total spending** | **101.3** | |
| Current spending | 95.2 | wages 31.0, goods and services 34.1, medical scheme 11.7, scholarships 6.2 |
| Capital | 6.1 | |

**2023 (FMI25):** revenue 117.3M, of which fishing is 43.8M, .tv 9.1M and grants 40.6M.

**Tuvalu Trust Fund (TTF) and Consolidated Investment Fund (CIF):**
- Mechanics:
  - The TTF distributes to the CIF only when its market value exceeds the "maintained value".
  - The IMF records those withdrawals as **financing, not as revenue**.
- 2024: **there was no distribution**, because in March 2024 the market value was 236.2M and the maintained value 241.2M (PRES25).
- Size (FMI25, 2024):
  - TTF ≈ 298% of GDP (≈ AUD 254M).
  - CIF ≈ 43% of GDP.
- Revenue from "interest, dividends and rents" (PRES25): 4.6M in 2022 and 0.3M in 2023.

**2024-25 Budget (PRES25, AUD):**
- Revenue 93.0M:
  - Fishing 39.0M.
  - Taxes 12.7M.
  - Commercial contracts (includes .tv) 10.9M.
  - Interest, dividends and rents 4.1M.
  - Other 1.8M.
  - Budget support 24.5M.
- Spending 97.0M:
  - Staffing 37.1M.
  - Goods and services 19.1M.
  - Subsidies and grants 10.3M.
  - Scholarships 6.4M.
  - Medical scheme 5.0M.
  - Capital 7.8M.
- Deficit −3.95M, covered by the CIF.

**Other fiscal indicators:**
- Public debt: 11.1% of GDP (FMI25, 2024).
- Reserves: AUD 105.8M (FMI25, 2024).

## 5. Employment and wages

**Labour force (CENSO22, 2022):**
- Population aged 15 or over: 7,288. The report also gives 7,016 in another table.
- Labour force **3,136**: employed 2,937, unemployed 199.
- Paid employed **2,847** and unpaid 90.
- Formality: formal 2,362 paid + 66 unpaid; informal 485 + 24.
- Participation 43.0%; employment rate 40.3%.
- Unemployment 6.3%: Funafuti 3.2%, outer islands 12.2%.

**Industry (CENSO22, % of residents aged 15 or over):**
- Public administration 10.6%.
- Manufacturing 4.2%.
- Education 3.4%.
- Trade 3.2%.
- Construction 2.9%.
- Administrative services 2.4%.
- Agriculture and fishing 2.3%.
- Finance 2.3%.
- Health 1.8%.
- Transport 1.6%.

**Main activity, aged 15 or over:**
- HIES22: household duties 48%, employment 35%.
- HIES16: public employee 22.4%, private employee 9.3%, subsistence 12.1%.
- HIES16: 66% of households have a public employee and 20% a private one.

**Public employment (NOM26):**
- Established positions in 2025-26: **1,360**, of which 1,017 are filled and 343 vacant.
- There are also **388 casual** and **62 project** staff, which gives ≈ **1,467** people.
- Change in positions: 1,110 in 2019 and a peak of 1,412 in 2024-25.
- Staff cost: 33.9M (2025-26) against an estimated 35.9M for 2024-25.
- FMI25 gives wages of 31.0M for 2024.

**Private employment:**
- ≈ **1,380** **[EST]**, calculated as 2,847 paid (census) − 1,467 public. Includes public enterprises.

**Wages:**
- Public mean: ≈ **AUD 25,300/year** **[EST]**, from 37.1M (staffing item in PRES25) / 1,467. With the IMF's 31.0M it would be ≈ 21,100.
- NOM26 does not publish a pay scale.
- Private mean: **[NOT FOUND]**.
  - HIES22 records only 28.0M of cash wages for all jobs, less than the public payroll, so it under-captures.
  - Also from HIES22: jobs abroad 0.84M; profit from own businesses 2.0M.

## 6. Income distribution (HIES)

**HIES22 (2022):**
- Total household income: AUD 49.52M/year.
- Per household:
  - Mean **27,526** (urban 34,533, rural 19,142).
  - Median 22,176.
- Composition of mean household income:
  - Employment 20,189.
  - Imputed rent 4,965.
  - Gifts and remittances 2,009.
  - Property 643.
  - Transfers 550.
  - Intermediate expenditure −829.

**HIES22 Gini:**
- Income **0.39**, with interval [0.36–0.42]; urban 0.38 and rural 0.38.
- Expenditure 0.34, with interval [0.31–0.36].

**Income Lorenz curve (HIES22):**
- The poorest 20% receive 6%.
- The poorest 50% receive 24%.
- The poorest 80% receive 56%, so the richest 20% receive 44%.

For expenditure, the same cut-offs give 9%, 28% and 59%.

**Income deciles [EST]:** a lognormal Lorenz curve (σ = 0.725) was fitted, which reproduces the Gini of 0.392 and the three points above.

| Decile | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Share of total income | 2.2% | 3.6% | 4.7% | 5.8% | 7.0% | 8.4% | 10.2% | 12.6% | 16.5% | 28.9% |
| Mean household income (AUD) | 6,165 | 9,965 | 12,981 | 16,018 | 19,344 | 23,221 | 28,054 | 34,659 | 45,325 | 79,527 |

HIES22 does not publish a table of income deciles.

**Per capita expenditure quintiles (HIES22):** expenditure totals of 6.08M, 9.01M, 9.96M, 12.79M and 15.01M AUD, i.e. 11.5% / 17.1% / 18.8% / 24.2% / 28.4%.

**HIES16 (2015/16):**
- Income Gini 0.43 (urban 0.44, rural 0.38).
- Per capita income quintiles: 770 / 1,570 / 2,390 / 3,680 / 6,985 AUD, i.e. 5.0 / 10.2 / 15.5 / 23.9 / 45.4% of the total.
- Mean household income 16,080.
- The World Bank considers these data unreliable for measuring poverty.

**Poverty (BMPOB, HIES 2010):**
- Basic needs poverty: 26.3% (Funafuti 27.5%, outer islands 24.8%).
- International lines: 3.6% below USD 2.15/day and 56.6% below USD 6.85/day.
- Gini 39.1.
- Official poverty with HIES22: **[NOT FOUND]**; the HIES22 report does not publish it.

## 7. Household expenditure

**HIES22 (2022):**
- Total expenditure **AUD 52.86M/year**.
- Per household: mean 29,383 (urban 34,095, rural 23,745); median 24,428.
- By origin:

| Origin | AUD M | % |
|---|---|---|
| Cash | 39.30 | 74% |
| Imputed rent | 8.93 | 17% |
| Gifts | 3.17 | 6% |
| Own production | 1.45 | 3% |

**Expenditure by COICOP category (HIES22, Table 12):**

| Category | AUD | % |
|---|---|---|
| Food | 18,224,647 | 34.5% |
| Housing and utilities | 13,595,658 | 25.7% |
| Restaurants and hotels | 3,655,358 | 6.9% |
| Furnishings and equipment | 3,401,476 | 6.4% |
| Alcohol, tobacco and kava | 2,746,598 | 5.2% |
| Communications | 2,466,271 | 4.7% |
| Transport | 2,430,197 | 4.6% |
| Recreation | 1,978,520 | 3.7% |
| Miscellaneous | 1,859,821 | 3.5% |
| Clothing | 1,707,870 | 3.2% |
| Transfers | 653,541 | 1.2% |
| Education | 128,170 | 0.2% |
| Health | 11,932 | 0.02% |

Detail of two categories:
- **Housing:**
  - Imputed rent 8.93M.
  - Rent paid 1.61M.
  - Electricity 1.91M.
  - Gas 1.02M.
- **Transport:**
  - Vehicle fuel 0.81M.
  - Motorcycles 0.77M.
  - Cars 0.33M.
  - Air 0.13M.
  - Boat 0.08M.

Health and education are almost free for households because the State covers them (medical scheme, scholarships).

**HIES16:** food 39.4%, housing 26.4%, transport 7.4%, alcohol 5.8%, communications 2.1%. 29% of food was own-produced, and 49% in rural areas.

**Imported fraction of consumption:** **[NOT FOUND]** as a published figure.
- **[EST]** ≈ **0.55** of total household expenditure. It assumes that ~75% of cash spending is on imported goods (processed food, rice, fuel, durable goods) and excludes imputed rent and own production.
- Reference: goods imports 2024 ≈ AUD 52.8M (61.8% of GDP) and services imports 66.2% of GDP (FMI25).

## 8. Remittances

**Balance of payments 2024 (FMI25):**
- Private remittances: **0.9% of GDP** (≈ **AUD 0.77M** [EST, converted with PIB24]).
- Compensation of employees abroad (seafarers and seasonal workers): 4.8% of GDP (≈ AUD 4.1M), recorded as primary income.
- Official transfers (secondary income): 38.1% of GDP.

**Cash remittances according to HIES22 (2022):**
- Received from abroad: AUD 367,498.
- From another island: 66,608.
- From the same island: 7,259.
- They are received by **19%** of households. Of these, 47% come from New Zealand and 31% from Funafuti.

**HIES16:** 29% of households received remittances, 910 AUD on average, with a total of 0.50M.

## 9. Foreign trade

**Balance of payments 2024 (FMI25, % of GDP):**

| Item | Exports | Imports |
|---|---|---|
| Goods | 0.6 | **61.8** (≈ AUD 52.8M) |
| Services | 20.4 | 66.2 |

Primary income:
- Fishing: 44.6.
- Investment: 17.3.
- Compensation of employees: 4.8.

Current account balance: +7.3.

Goods exports are minimal. Foreign currency comes in through fishing licences, .tv, grants and the trust funds.

## 10. Firms

**Public enterprises (FRR25, 2025): 8.**
- Financial (2):
  - National Bank of Tuvalu (NBT).
  - Development Bank of Tuvalu (DBT).
- Non-financial (6):
  - Tuvalu Post Ltd (TPL).
  - Tuvalu Broadcasting Corp. (TVBC).
  - Tuvalu Maritime Training Institute (TMTI).
  - National Fishing Corp. (NAFICOT).
  - Tuvalu Electricity Corp. (TEC).
  - Tuvalu Telecom Corp. (TTC).
- TEC and TTC moved from "public enterprises" to SOEs under a different regime.
- Value added of public enterprises: AUD 8.6M in 2024 (PIB24).

**Missing data:**
- Number of registered companies: **[NOT FOUND]**. There is no public registry with counts.
- Cooperatives (*fusi*, each island's store or copra cooperatives): **[NOT FOUND]**, neither their number nor their sales. There is typically one per island, but this is not verified.

**Private sector indicators:**
- Private market sector: AUD 21.6M of value added in 2024 (PIB24).
- Profit of household businesses: 2.0M/year (HIES22).

## 11. Subsistence production

**HIES22 (2022):**
- Own production is **3% of consumption** and **5% of income** of households.
- 78% of households do some primary activity: livestock 75%, fishing 17%, agriculture 16%.
- Income from primary activity (AUD/year):

| Activity | AUD |
|---|---|
| Subsistence crops | 766,274 |
| Subsistence livestock | 225,530 |
| Subsistence fishing | 325,289 |
| Fish sold | 942,446 |
| Handicrafts sold | 737,748 |

**CENSO22:**
- 19% of households harvested crops.
- 16.2% harvested pulaka (swamp taro) in the last 30 days; on the outer islands, 33.8%.
- Pigs: 11,341, in 71.8% of households.
- Chickens: 13,986, in 33.6% of households.

**Other indicators:**
- Informal household sector in GDP 2024: AUD 12.8M (≈15%). Agriculture, livestock and fishing: 6.6M (PIB24).
- HIES16: 89.6% of households did primary activities, and subsistence was 9.8% of expenditure.

## Gaps and caveats

**Missing data:**
- Mean private wage.
- Number of registered companies and of *fusi* cooperatives.
- Official poverty with HIES 2022.
- Imported fraction of consumption; remains **[EST]**.
- Pacific Data Hub data (403) and WDI series in USD; GDP in USD is **[EST]**.

**Inconsistencies between sources:**
- Population: census 10,632, HIES 10,941 de jure, IMF 9,853 for 2024.
- Remittances: 0.77M according to the BoP and 0.44M according to the HIES.

**Period differences:**
- Fiscal year: the budget runs from July to June since 2024-25. The IMF figures are by calendar year 2024.
- Calibrating against GDP 2024 with HIES 2022 implies a 2-year difference; nominal GDP grew ~9.5% between 2022 and 2024.
