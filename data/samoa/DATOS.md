# Samoa — datos para calibrar la simulación

> Recopilado el 2026-10-04. Montos en **WST (tala)**, año fiscal 2023/24 (julio–junio) salvo que se indique. Tipo de cambio: **1 USD = 2.76 WST** (FMI CR 25/32, promedio FY2023/24). **[EST]** marca una estimación derivada (no publicada) y **[NO ENCONTRADO]** un dato que falta. Los parámetros para el modelo están en `samoa.json` y `scenarios/samoa.toml`.

## Fuentes

| Clave | Documento | URL |
|---|---|---|
| CENSO21 | Population and Housing Census 2021, Factsheet y Final Report (SBS, 2022) | https://sbs.gov.ws/documents/census/2021/Factsheet-Samoa-PHC2021SBS_21112022_v4FINAL.pdf · https://sbs.gov.ws/documents/census/2021/Census-2021-Final-Report_221122_051222.pdf |
| HIES23 | Household Income and Expenditure Survey 2023, informe final (SBS) | https://www.sbs.gov.ws/documents/economics/hies2023/Samoa_2023_HIES_Report_Final.pdf |
| POB23 | Monetary Poverty Report 2023 (SBS/BM) | https://www.sbs.gov.ws/documents/social/mpi/Monetary-poverty-report2023.pdf |
| POB22 | Hardship & Poverty Report 2022, sobre HIES 2018 (SBS) | https://sbs.gov.ws/hies-and-poverty/ |
| BMPOB | World Bank, Samoa Poverty Brief | https://documents1.worldbank.org/curated/en/099734001132520492/pdf/IDU-0aab9b35-bdc9-4e60-bbb4-a67471ae24f4.pdf |
| FMI25 | IMF Article IV 2024, Country Report 25/32 (publicado 2025) | https://www.imf.org/-/media/files/publications/cr/2025/english/1wsmea2025001-print-pdf.pdf · https://www.elibrary.imf.org/view/journals/002/2025/032/article-A001-en.xml |
| FMISI | IMF Selected Issues, Country Report 25/33 (remesas; datos del Central Bank of Samoa) | https://www.imf.org/-/media/files/publications/cr/2025/english/1wsmea2025002-print-pdf.pdf |
| EMP24 | SBS Employment Statistics, trimestre junio 2024 (registros SNPF) | https://www.sbs.gov.ws/documents/Employment_Report/2024/june/Employment-Report_June-2024-Quarter.pdf |
| PSC24 | Public Service Commission, Annual Report FY2023-24 | https://www.psc.gov.ws/wp-content/uploads/2026/04/PSC-Annual-Report-FY2023-2024_English.Final_.pdf |
| MPE24 | Ministry of Public Enterprises, Annual Report 2024 (y 2022-23) | https://www.mpe.gov.ws/wp-content/uploads/2025/07/MPE-AR-2024Eng.pdf · https://www.mpe.gov.ws/wp-content/uploads/2024/09/Annual-Report-2022-2023_.pdf |
| TUR24 | SBS International Arrival Statistics, anual 2024 | https://www.sbs.gov.ws/documents/social/International_Arrival_Statistics/2024/Annual_24.pdf |

Pacific Data Hub / SPC devolvieron 403. Los PDF del FMI se descargaron y se extrajeron con `pdftotext`.

## 1. Población

**CENSO21 (noviembre 2021):**
- Población total **205,557**, con crecimiento de 0.9%/año desde 2016. En hogares privados viven 204,636.
- Por edad: 0–14 años 79,079; 15–64 años 114,929; 65 o más 11,373.
- Población de 15 o más: **126,302**, así que `adults_share` = **0.614**.

**HIES23:** 209,184 personas en hogares.

## 2. Hogares

- CENSO21: **31,137** hogares privados, con tamaño medio **6.6**.
- HIES23: 32,040 hogares, con tamaño medio 6.5.
- CENSO21: 3,221 hogares (11.8%) tienen trabajadores temporeros en Australia o Nueva Zelanda (RSE/PALM).

## 3. PIB

**FMI25:**
- PIB nominal FY2023/24: **2,943M WST**. FY2022/23: 2,562M.
- Crecimiento real 9.4% (rebote del turismo y CHOGM 2024).
- PIB per cápita ≈ USD 5,070.

**Pesos externos (FY2023/24, % del PIB):**
- Turismo 21.0%.
- Transferencias privadas netas 26.4%.
- Importaciones de bienes 41.3%.

## 4. Gobierno: ingresos y gastos

**FMI25 Tabla 3a, FY2023/24, WST millones:**

| Concepto | WST M | Detalle |
|---|---|---|
| **Ingreso total** | **1,060** | |
| Impuestos | 779 | renta 178, IVA (VAGST) 316, selectivos 179, comercio 87 |
| Donaciones (grants) | 181 | |
| Otros | 100 | incluye licencias de pesca, no desglosadas |
| **Gasto total** | **763** | |
| Remuneraciones | 295 | |
| Bienes y servicios | 208 | |
| Transferencias a unidades extrapresupuestarias | 186 | |
| Prestaciones sociales | 35 | pensión universal de adultos mayores |
| Subsidios | 10 | |
| Inversión | 8 | |

- Saldo: superávit de 297M.
- Deuda pública: 27.7% del PIB.
- Samoa no tiene dominio tipo .tv ni fondo fiduciario con reparto al presupuesto. Las licencias de pesca son menores: `fishing` = 1M **[EST]**.

## 5. Empleo y salarios

**Fuerza de trabajo (CENSO21, 15 años o más):**
- Fuerza de trabajo 54,865 (43.4%): ocupados 48,335, desocupados 6,530 (11.9%).
- Actividad principal:
  - Asalariados 25,849.
  - Empleadores 540.
  - Cuenta propia 3,070.
  - Trabajo agrícola familiar 17,437.
  - Tareas domésticas 48,471.
- Por rama:
  - Agricultura y pesca 17,066.
  - Comercio 5,524.
  - Administración pública 4,706.
  - Educación 2,987.
  - Manufactura 2,483.
  - Transporte 2,154.
  - Construcción 1,924.
  - Alojamiento y comida 1,877.

**HIES23 (actividad principal, 15 o más):** empleado 35,307; actividad primaria 31,840; negocio propio 7,721.

**Empleo formal (EMP24, cotizantes SNPF):**
- FY2023/24: **25,964** asalariados y salarios por **669.1M**, con media **25,771/año**.
- Junio 2024: 26,116 asalariados.
- Por rama:
  - Administración pública 26.4% (≈ 6,895).
  - Comercio 16.0%.
  - Otros servicios 11.2%.
  - Secundario 8.9%.
  - Transporte 6.5%.
  - Servicios personales 5.4%.
  - Educación 5.4%.
  - Alojamiento 5.3%.
  - Primario 0.6%.
- Salario trimestral medio:
  - Comunicaciones 17,188; agua 15,892; electricidad 14,123; finanzas 12,102.
  - Administración pública (hombres) 7,032, o sea ≈ 28k/año.
  - Comercio (hombres) 4,745.
  - Educación ≈ 3,000; otros servicios 3,000–3,600.

**Sector público:**
- PSC24: 20 ministerios con **5,523** puestos ocupados de 6,214 aprobados (MESC 2,010 y MOH 1,410 aprobados).
- Empleo del gobierno en el modelo: **8,000** **[EST]**.
  - SNPF administración pública ≈ 6,895, más ≈ 1,100 docentes y personal de salud públicos clasificados en otras ramas.
  - Cuadra con PSC más policía y órganos constitucionales.
- Salario público medio: ≈ **33,500** **[EST]**, de 295M de remuneraciones / 1.10 (aporte patronal SNPF) / 8,000.
- Empresas públicas: ≈ 3,000 empleados **[EST]**; no hay total publicado.

**Empleo privado en el modelo:** ≈ **27,000** **[EST]**, de los formales SNPF menos los públicos, más ≈ 9,000 asalariados informales, contrastado con los 35,307 del HIES23.

**Salario privado medio: [NO ENCONTRADO]** por separado. El HIES23 da 1,192.9M de remuneración de asalariados (todos los empleos, incluye informales y pagos en especie), 1.8 veces la planilla SNPF.

## 6. Distribución del ingreso (HIES)

**HIES23, Tablas 4, 5 y 66–70:**
- Ingreso total de hogares **2,030.46M/año**.
- Por hogar: media **63,373** (urbano 79,159, rural 59,817).
- Per cápita: **9,707**.

| Componente | WST M |
|---|---|
| Remuneración de asalariados | 1,192.9 |
| Agricultura, pesca y artesanía | 304.9 |
| Remesas en efectivo | 172.1 |
| Regalos recibidos | 138.7 |
| Renta imputada | 174.8 |
| Producción propia consumida | 95.8 (dentro de los rubros anteriores) |
| Propiedad | 33.2 |
| Transferencias (pensiones) | 28.1 |
| Ocasional | 24.4 |
| Gasto intermedio | −39.2 |

**Gini (HIES23 Tabla 12):**
- Ingreso per cápita **0.488**: urbano 0.501, rural 0.473. **Esta es la meta sin DL.**
- Gasto per cápita: 0.394.

**Otras medidas de Gini y pobreza:**
- POB23: Gini del consumo 34.2 [33.1–35.3]; el 10% más rico tiene 27.3% del consumo y el 10% más pobre 3.2%; pobreza 15.2%.
- BMPOB: Gini 38.7 (2013); pobreza 21.9% (2018).
- POB22 (HIES 2018): Gini de hogar 0.58. No es comparable (otra unidad); se descarta.
  - Composición del ingreso 2018: salarios 48.2%, producción propia 13.5%, remesas 7.5%, agricultura comercial 4.6%.

**Deciles de ingreso per cápita [EST]:**
- El HIES23 no publica deciles de ingreso.
- Se ajustó una lognormal con σ = 0.927 al Gini 0.488, que da L(0.2)=0.038, L(0.5)=0.177, L(0.8)=0.466.

| Decil | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Participación | 1.4% | 2.5% | 3.5% | 4.6% | 5.8% | 7.3% | 9.3% | 12.2% | 17.3% | 36.2% |

## 7. Gasto de los hogares

**HIES23 Tabla 9:**
- Gasto total **1,962.7M/año**; por hogar 61,257.
- Incluye 275.1M de transferencias en efectivo a la iglesia y al *fa'alavelave* (obligaciones ceremoniales) y 39.2M de gasto intermedio.

| COICOP | WST M | % del total |
|---|---|---|
| Alimentos | 565.1 | 28.8% |
| Vivienda y servicios básicos (incluye renta imputada ≈ 174.8) | 261.5 | 13.3% |
| Restaurantes y hoteles | 234.7 | 12.0% |
| Transporte | 212.7 | 10.8% |
| Alcohol y tabaco | 66.8 | 3.4% |
| Misceláneos | 65.1 | 3.3% |
| Vestuario | 61.2 | 3.1% |
| Muebles | 60.2 | 3.1% |
| Comunicaciones | 53.9 | 2.7% |
| Recreación | 31.3 | 1.6% |
| Educación | 25.9 | 1.3% |
| Salud | 9.9 | 0.5% |
| Transferencias (iglesia, fa'alavelave) | 275.1 | 14.0% |

**Gasto de consumo:** ≈ 1,648M, o **1,473M** sin renta imputada.

**`spend_share` por rubro [EST]**, reasignado sobre los 1,473M:

| Rubro | `spend_share` | Qué incluye |
|---|---|---|
| comercio | 0.48 | 75% de alimentos, alcohol, ropa, muebles, combustible y vehículos |
| turismo_hoteles | 0.15 | restaurantes y hoteles; incluye catering de ceremonias |
| servicios | 0.10 | comunicaciones, educación, salud, misceláneos |
| agricultura_pesca | 0.09 | ≈ 25% de alimentos: producto fresco de mercado |
| transporte | 0.08 | pasajes, fletes |
| empresas_publicas | 0.06 | electricidad y agua, ≈ 86.7M de vivienda sin renta imputada |
| construccion | 0.02 | |
| manufactura | 0.02 | |

**Fracción importada:** **[NO ENCONTRADO]**. Se usa ≈ 0.6 **[EST]**, con importaciones de bienes USD 441.1M = 41% del PIB y exportaciones de bienes USD 37.9M (FMI25).

## 8. Remesas

**Balanza de pagos (FMISI, datos CBS, FY2023/24):**
- Remesas totales **877.0M**, de las que **696.6M** van a hogares.
- Por origen: Nueva Zelanda 334M (15% del PIB), Australia 299M (13%).
- Peso en el PIB: ≈ 25% antes de la pandemia y ≈ 35% en 2022.
- FMI25: transferencias privadas netas USD 282M (26.4% del PIB).

**HIES23:**
- Remesas en efectivo 172.1M más regalos recibidos 138.7M = **310.8M**.
- Las reciben **28,848** hogares (Tabla 51), es decir **0.89** de 32,040. El comunicado dice "más de 80%".

**En el modelo:** `remittances` = **310.8M**, el valor HIES, por coherencia con el Gini HIES y su ingreso total.
- Con 696.6M (BoP) el ingreso medio per cápita sube ≈ 25% y el Gini casi no cambia (smoke: 0.447 vs 0.449).
- La brecha entre ambas fuentes es la subdeclaración de encuesta habitual.

## 9. Turismo y comercio exterior

**Ingresos por turismo (FMI25 Tabla 2):** FY2023/24 **USD 224.4M**, ≈ **619M WST** (21.0% del PIB).

**Llegadas (TUR24):**
- 179,590 visitantes en 2024 y 174,967 en 2023.
- Alojamiento: 35.8% en hoteles, 56.7% con familia (diáspora VFR).

**Cómo entra en el modelo:**
- El esquema no tiene campo de turismo, así que se mapea a `ext.dottv` = 619M, con un comentario en el toml.
- Como los demás ingresos externos del gobierno, es solo una etiqueta de arista hacia el gobierno: **el gasto de turistas no llega a las ventas de `turismo_hoteles`**.
- Ese rubro vende solo a hogares (gasto en restaurantes y hoteles del HIES) y al gobierno.
- Es una limitación conocida: la utilidad hotelera de origen turístico no está en la distribución simulada.

## 10. Empresas

**Public bodies (MPE24): 27.**
- 15 de comercio (*public trading bodies*), con ingresos de 397.8M en 2024:
  - DBS, EPC (electricidad), PAL (Polynesian Airlines), PTO, SAA (aeropuertos), SHC, SIFA, SLC, SPA (puertos), SPL, SSC (navegación), SSS, STEC, SWA (agua), UTOS.
- 2 mutuales: SLAC y SNPF.
- 10 de beneficio público: NKFS, NUS, SFESA, SQA, SROS, SSFA, STA, LTA, ACC, GCA.

**Privadas:**
- Número de empresas registradas: **[NO ENCONTRADO]**. No hay conteo público del registro.
- CENSO21: 540 empleadores y 3,070 trabajadores por cuenta propia.
- Los `count` por rubro del toml son **[EST]**:

| Rubro | `count` |
|---|---|
| comercio | 2,000 (*faleoloa* de aldea y supermercados de Apia) |
| agricultura_pesca | 1,500 |
| servicios | 600 |
| transporte | 400 |
| turismo_hoteles | 250 |
| construccion | 150 |
| manufactura | 100 |
| empresas_publicas | 27 |

## 11. Producción de subsistencia

**HIES23:**
- Producción propia consumida: **95.8M** (4.7% del ingreso); el 71% de los hogares tiene alguna.
- Por persona: 95.8M / 209,184 = **458 WST**, que es `subsistence_per_capita`.
- Renta imputada: 174.8M / 209,184 = **836 WST** por persona, que es `imputed_rent_per_capita`.
- Ingreso agrícola, pesquero y artesanal (incluye ventas): 304.9M.

## 12. Calibración y smoke

**Corrida de prueba:**
- Copia temporal del toml a escala 0.05 y 60 días (1,557 hogares, 6,311 adultos, 252 comercios), seed 7.
- Comando: `target/release/economia samoa_smoke.toml`, corrido fuera de `scenarios/`.

**Primera versión:** `wage_sigma` por defecto 0.4, `owner_pool` 0.06, márgenes 0.12–0.4 y salarios privados según SNPF.
- Gini base **0.396**, frente a la meta de 0.488.
- Ingreso medio per cápita 7,504, frente a 9,707 del HIES.

**Ajustes [EST], probados uno a uno:**
- `wage_sigma` = 1.0 en todos los rubros y 0.6 en el gobierno.
  - Representa la mezcla formal/informal dentro de cada rubro; el SNPF muestra salarios trimestrales de 3k a 17k según la rama.
  - Solo esto lleva el Gini a ≈ 0.42–0.45.
- `owner_pool` = 0.02.
  - Se basa en empleadores más cuenta propia del CENSO21 (2.9% de 15+).
  - Concentra la propiedad de los comercios.
- Salarios privados ×1.4 sobre la conjetura SNPF, para acercar la masa salarial a la remuneración HIES (1,192.9M frente a 669.1M SNPF).
- Márgenes ×1.5:
  - comercio 0.18, servicios 0.30, agricultura_pesca 0.60.
  - turismo_hoteles, construccion, transporte y manufactura 0.22.
  - empresas_publicas 0.15.

**Resultado final del smoke:**
- Gini base **0.490**, frente a la meta de 0.488.
- Ingreso medio per cápita 8,907, frente a 9,707 del HIES (−8%).
- Participaciones: 20% más pobre 4.9% (lognormal EST 3.8%); 10% más rico 40.3% (EST 36.2%).
- Gini con DL (x_min 0.01, x_ag 0.005): 0.368.

## Huecos y advertencias

**Datos que faltan:**
- Número de empresas privadas por rubro.
- Empleados de las empresas públicas.
- Salario privado medio.
- Fracción importada del consumo.
- Licencias de pesca. Todos estos quedan como **[EST]**.

**Fuentes que no cuadran:**
- Remesas: la BoP (696.6M a hogares) duplica al HIES (310.8M). El modelo usa el HIES.
- Ingreso laboral: el HIES (1,193M) casi duplica la planilla SNPF (669M). El modelo queda en un punto intermedio.

**Limitación del modelo:** el turismo (619M) no entra como demanda de hoteles; está mapeado a `dottv` solo como etiqueta.

**Gini alternativos:** el Gini de consumo (0.342) es mucho menor que el de ingreso (0.488). La meta usa el de ingreso porque es lo que mide la simulación.
