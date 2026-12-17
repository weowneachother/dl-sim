# Tuvalu — datos para calibrar la simulación

> Recopilado el 2026-10-04. Montos en AUD (la moneda local) salvo que se indique otra cosa. **[EST]** marca una estimación derivada (no publicada) y **[NO ENCONTRADO]** un dato que falta. Los parámetros para el modelo están en `tuvalu.json`.

## Fuentes

| Clave | Documento | URL |
|---|---|---|
| CENSO22 | Population and Housing Census 2022, informe (CSD, 2023-24) | https://stats.gov.tv/download/85/population-and-housing-census/1836/tuvalu_2022_census_report.pdf |
| HIES22 | Household Income and Expenditure Survey 2022 (SPC/CSD, 2024) | https://stats.gov.tv/download/86/household-income-and-expenditure-survey-hies/1652/tuvalu_2022_hies_report.pdf |
| HIES16 | HIES 2015/16 (CSD/SPC, 2018) | https://finance.gov.tv/wp-content/uploads/2022/05/HIES-2016-Report.pdf |
| PIB24 | Tuvalu GDP 2024 (CSD, 31-oct-2025), informe y tablas | https://stats.gov.tv/download/70/national-accounts/1948/gdp-tables-2024.xlsx · https://stats.gov.tv/news/tuvalu-gdp-2024/ |
| FMI25 | IMF Article IV 2025, Country Report 25/257 (copia alojada por el ADB) | https://www.adb.org/sites/default/files/linked-documents/58548-001-imf.pdf · página oficial: https://www.imf.org/en/Publications/CR/Issues/2025/09/12/Tuvalu-2025-Article-IV-Consultation-Press-Release-Staff-Report-and-Statement-by-the-570252 |
| PRES25 | National Budget 2024-2025 (Min. Finanzas) | https://finance.gov.tv/wp-content/uploads/2024/07/National-Budget-2024-2025.pdf |
| NOM26 | Nominal Roll 2025-2026 (Min. Finanzas) | https://finance.gov.tv/wp-content/uploads/2025/07/2025-2026-Nominal-Roll.pdf |
| FRR25 | Fiscal Risk Report 2025 (Min. Finanzas) | https://finance.gov.tv/wp-content/uploads/2025/04/2025-FISCAL-RISK-REPORT.pdf |
| BMPOB | World Bank, Tuvalu Poverty Brief (oct 2024) | https://documents1.worldbank.org/curated/en/099710201132510971/pdf/IDU11fef57d11654c14c2119d901b3b2ac18af91.pdf |

El Pacific Data Hub (pacificdata.org) devolvió 403 y no se pudo consultar. Las cifras del WB WDI no se bajaron por separado, porque el PIB oficial (CSD) y la balanza de pagos (FMI) son más recientes.

## 1. Población

**Totales (CENSO22, 2022):**
- Población residente: **10,632** personas.
- Enumerada: 10,643 (5,507 hombres, 5,136 mujeres).
- Censos anteriores: 10,640 (2012) y 10,507 (2017).
- El FMI25 estima **9,853** para 2024 y señala que la emigración genera escasez de mano de obra.

**Por isla (residentes, CENSO22, 2022):**

| Isla | Personas | Hogares |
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

Las islas exteriores suman 4,030 personas y 819 hogares.

**Estructura etaria (CENSO22):**
- 0–14 años: 34%.
- 15–59 años: 56%.
- 60 años o más: 10%.
- Mediana: 24 años.

## 2. Hogares

**CENSO22 (2022):**
- **1,799** hogares.
- Tamaño medio **6.0** personas: Funafuti 6.8, islas exteriores 5.1.

**HIES22 (2022):**
- 1,799 hogares, población de jure 10,941.
- Tamaño medio 6.1: urbano 6.9, rural 5.1.

**HIES16:** 1,872 hogares (870 urbanos, 1,002 rurales).

## 3. PIB

**Fuente PIB24, AUD millones, precios corrientes:**

| Año | 2016 | 2019 | 2022 | 2023 | 2024 |
|---|---|---|---|---|---|
| PIB nominal | 55.6 | 77.4 | 78.1 | 76.1 | **85.5** |

**2024:**
- PIB real: 60.7M AUD a precios de 2016, con crecimiento de **+3.1%**.
- PIB per cápita: **AUD 8,680** (FMI25, 2024).
- Con el censo como denominador da ≈ 8,040 **[EST]**.
- PIB en USD: ≈ **USD 56M** **[EST]**, convirtiendo 85.5M AUD al promedio 2024 de ≈ 0.66 USD/AUD. No es un dato WDI.
- Inflación (IPC): 1.2% (FMI25).

**Por sector (PIB24, 2024, AUD millones, precios corrientes):**

| Sector | AUD M | Notas |
|---|---|---|
| Administración pública | 20.1 | |
| Comercio | 10.9 | |
| Construcción | 8.3 | |
| Educación | 7.5 | |
| Finanzas | 6.7 | |
| Agricultura, ganadería y pesca | 6.6 | cultivos 2.1, ganado 2.5, pesca 2.0 |
| Salud | 6.2 | |
| Inmobiliario | 5.7 | 5.2 es vivienda propia imputada |
| Transporte | 3.6 | |
| Hoteles y restaurantes | 2.1 | |
| Manufactura | 1.4 | |
| Artes | 1.3 | |
| Comunicaciones | 1.0 | |
| Servicios profesionales | 0.8 | |
| Electricidad y agua | −2.0 | negativo |
| FISIM | −1.1 | servicios financieros medidos indirectamente |
| Impuestos netos | 6.4 | |

**Composición real 2024:**
- Primario 7.4%.
- Industria 10.7%.
- Servicios 74.6%.
- Impuestos 7.2%.

**Por sector institucional (2024, AUD millones):**
- Gobierno (no de mercado): 35.8.
- Sector privado de mercado: 21.6.
- Hogares informales: 12.8 (≈15% del PIB).
- Empresas públicas: 8.6.

Gobierno y empresas públicas suman ≈ la mitad del PIB.

## 4. Gobierno: ingresos y gastos

**Ejecución 2024 (FMI25, clasificación GFS, AUD millones):**

| Concepto | AUD M | Detalle |
|---|---|---|
| **Ingreso total** | **94.2** | |
| Licencias de pesca | 38.1 | 44.6% del PIB en la BoP como ingreso primario |
| Dominio .tv | 11.2 | |
| Donaciones (grants) | 23.8 | |
| Impuestos | 14.5 | renta personal 4.4, renta de empresas 3.1, impuesto al consumo (TCT) 4.5, resto aduanas y otros |
| Otros | ≈ 6.6 | **[EST]**, residuo |
| **Gasto total** | **101.3** | |
| Gasto corriente | 95.2 | salarios 31.0, bienes y servicios 34.1, esquema médico 11.7, becas 6.2 |
| Capital | 6.1 | |

**2023 (FMI25):** ingreso 117.3M, del que pesca es 43.8M, .tv 9.1M y donaciones 40.6M.

**Tuvalu Trust Fund (TTF) y Consolidated Investment Fund (CIF):**
- Mecánica:
  - El TTF reparte al CIF solo cuando su valor de mercado supera el "valor mantenido".
  - El FMI registra esos retiros como **financiamiento, no como ingreso**.
- 2024: **no hubo distribución**, porque en marzo de 2024 el valor de mercado era 236.2M y el valor mantenido 241.2M (PRES25).
- Tamaño (FMI25, 2024):
  - TTF ≈ 298% del PIB (≈ AUD 254M).
  - CIF ≈ 43% del PIB.
- Ingresos por "intereses, dividendos y rentas" (PRES25): 4.6M en 2022 y 0.3M en 2023.

**Presupuesto 2024-25 (PRES25, AUD):**
- Ingreso 93.0M:
  - Pesca 39.0M.
  - Impuestos 12.7M.
  - Contratos comerciales (incluye .tv) 10.9M.
  - Intereses, dividendos y rentas 4.1M.
  - Otros 1.8M.
  - Apoyo presupuestario 24.5M.
- Gasto 97.0M:
  - Personal (staffing) 37.1M.
  - Bienes y servicios 19.1M.
  - Subsidios y donaciones 10.3M.
  - Becas 6.4M.
  - Esquema médico 5.0M.
  - Capital 7.8M.
- Déficit −3.95M, cubierto con el CIF.

**Otros indicadores fiscales:**
- Deuda pública: 11.1% del PIB (FMI25, 2024).
- Reservas: AUD 105.8M (FMI25, 2024).

## 5. Empleo y salarios

**Fuerza de trabajo (CENSO22, 2022):**
- Población de 15 años o más: 7,288. El informe también da 7,016 en otra tabla.
- Fuerza de trabajo **3,136**: ocupados 2,937, desocupados 199.
- Ocupados pagados **2,847** y no pagados 90.
- Formalidad: formales 2,362 pagados + 66 no pagados; informales 485 + 24.
- Participación 43.0%; tasa de ocupación 40.3%.
- Desempleo 6.3%: Funafuti 3.2%, islas exteriores 12.2%.

**Rama de actividad (CENSO22, % de los residentes de 15 años o más):**
- Administración pública 10.6%.
- Manufactura 4.2%.
- Educación 3.4%.
- Comercio 3.2%.
- Construcción 2.9%.
- Servicios administrativos 2.4%.
- Agricultura y pesca 2.3%.
- Finanzas 2.3%.
- Salud 1.8%.
- Transporte 1.6%.

**Actividad principal, 15 años o más:**
- HIES22: tareas del hogar 48%, empleo 35%.
- HIES16: empleado público 22.4%, empleado privado 9.3%, subsistencia 12.1%.
- HIES16: el 66% de los hogares tiene un asalariado público y el 20% uno privado.

**Empleo público (NOM26):**
- Puestos de planta en 2025-26: **1,360**, de los que 1,017 están ocupados y 343 vacantes.
- Además hay **388 casuales** y **62 de proyecto**, lo que da ≈ **1,467** personas.
- Evolución de puestos: 1,110 en 2019 y un máximo de 1,412 en 2024-25.
- Costo de personal: 33.9M (2025-26) frente a 35.9M estimado para 2024-25.
- El FMI25 da salarios de 31.0M para 2024.

**Empleo privado:**
- ≈ **1,380** **[EST]**, calculado como 2,847 pagados (censo) − 1,467 públicos. Incluye las empresas públicas.

**Salarios:**
- Público medio: ≈ **AUD 25,300/año** **[EST]**, de 37.1M (partida de personal del PRES25) / 1,467. Con los 31.0M del FMI daría ≈ 21,100.
- El NOM26 no publica escala salarial.
- Privado medio: **[NO ENCONTRADO]**.
  - El HIES22 registra solo 28.0M de salarios en efectivo para todos los empleos, menos que la planilla pública, así que subcaptura.
  - Del mismo HIES22: empleos en el exterior 0.84M; ganancia de negocios propios 2.0M.

## 6. Distribución del ingreso (HIES)

**HIES22 (2022):**
- Ingreso total de hogares: AUD 49.52M/año.
- Por hogar:
  - Media **27,526** (urbano 34,533, rural 19,142).
  - Mediana 22,176.
- Composición del ingreso medio por hogar:
  - Empleo 20,189.
  - Renta imputada 4,965.
  - Regalos y remesas 2,009.
  - Propiedad 643.
  - Transferencias 550.
  - Gasto intermedio −829.

**Gini HIES22:**
- Ingreso **0.39**, con intervalo [0.36–0.42]; urbano 0.38 y rural 0.38.
- Gasto 0.34, con intervalo [0.31–0.36].

**Curva de Lorenz del ingreso (HIES22):**
- El 20% más pobre recibe 6%.
- El 50% más pobre recibe 24%.
- El 80% más pobre recibe 56%, así que el 20% más rico recibe 44%.

En gasto, los mismos cortes dan 9%, 28% y 59%.

**Deciles de ingreso [EST]:** se ajustó una Lorenz lognormal (σ = 0.725), que reproduce el Gini de 0.392 y los tres puntos anteriores.

| Decil | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Participación en el ingreso total | 2.2% | 3.6% | 4.7% | 5.8% | 7.0% | 8.4% | 10.2% | 12.6% | 16.5% | 28.9% |
| Ingreso medio por hogar (AUD) | 6,165 | 9,965 | 12,981 | 16,018 | 19,344 | 23,221 | 28,054 | 34,659 | 45,325 | 79,527 |

El HIES22 no publica una tabla de deciles de ingreso.

**Quintiles de gasto per cápita (HIES22):** sumas de gasto de 6.08M, 9.01M, 9.96M, 12.79M y 15.01M AUD, es decir 11.5% / 17.1% / 18.8% / 24.2% / 28.4%.

**HIES16 (2015/16):**
- Gini del ingreso 0.43 (urbano 0.44, rural 0.38).
- Quintiles de ingreso per cápita: 770 / 1,570 / 2,390 / 3,680 / 6,985 AUD, o sea 5.0 / 10.2 / 15.5 / 23.9 / 45.4% del total.
- Ingreso medio por hogar 16,080.
- El Banco Mundial considera estos datos poco fiables para medir pobreza.

**Pobreza (BMPOB, HIES 2010):**
- Pobreza de necesidades básicas: 26.3% (Funafuti 27.5%, islas exteriores 24.8%).
- Líneas internacionales: 3.6% bajo USD 2.15/día y 56.6% bajo USD 6.85/día.
- Gini 39.1.
- Pobreza oficial con el HIES22: **[NO ENCONTRADO]**; el informe HIES22 no la publica.

## 7. Gasto de los hogares

**HIES22 (2022):**
- Gasto total **AUD 52.86M/año**.
- Por hogar: media 29,383 (urbano 34,095, rural 23,745); mediana 24,428.
- Por origen:

| Origen | AUD M | % |
|---|---|---|
| Efectivo | 39.30 | 74% |
| Renta imputada | 8.93 | 17% |
| Regalos | 3.17 | 6% |
| Autoproducción | 1.45 | 3% |

**Gasto por categoría COICOP (HIES22, Tabla 12):**

| Categoría | AUD | % |
|---|---|---|
| Alimentos | 18,224,647 | 34.5% |
| Vivienda y servicios básicos | 13,595,658 | 25.7% |
| Restaurantes y hoteles | 3,655,358 | 6.9% |
| Muebles y equipamiento | 3,401,476 | 6.4% |
| Alcohol, tabaco y kava | 2,746,598 | 5.2% |
| Comunicaciones | 2,466,271 | 4.7% |
| Transporte | 2,430,197 | 4.6% |
| Recreación | 1,978,520 | 3.7% |
| Misceláneos | 1,859,821 | 3.5% |
| Vestuario | 1,707,870 | 3.2% |
| Transferencias | 653,541 | 1.2% |
| Educación | 128,170 | 0.2% |
| Salud | 11,932 | 0.02% |

Detalle de dos categorías:
- **Vivienda:**
  - Renta imputada 8.93M.
  - Arriendo pagado 1.61M.
  - Electricidad 1.91M.
  - Gas 1.02M.
- **Transporte:**
  - Combustible de vehículos 0.81M.
  - Motos 0.77M.
  - Autos 0.33M.
  - Avión 0.13M.
  - Barco 0.08M.

Salud y educación son casi gratuitas para los hogares porque el Estado las cubre (esquema médico, becas).

**HIES16:** alimentos 39.4%, vivienda 26.4%, transporte 7.4%, alcohol 5.8%, comunicaciones 2.1%. El 29% de los alimentos era autoproducido, y el 49% en zonas rurales.

**Fracción importada del consumo:** **[NO ENCONTRADO]** como dato publicado.
- **[EST]** ≈ **0.55** del gasto total de hogares. Supone que ~75% del gasto monetario es en bienes importados (alimentos procesados, arroz, combustible, bienes durables) y excluye la renta imputada y la autoproducción.
- Referencia: importaciones de bienes 2024 ≈ AUD 52.8M (61.8% del PIB) y de servicios 66.2% del PIB (FMI25).

## 8. Remesas

**Balanza de pagos 2024 (FMI25):**
- Remesas privadas: **0.9% del PIB** (≈ **AUD 0.77M** [EST, convertido con el PIB24]).
- Compensación de empleados en el exterior (marinos y temporeros): 4.8% del PIB (≈ AUD 4.1M), que se registra como ingreso primario.
- Transferencias oficiales (ingreso secundario): 38.1% del PIB.

**Remesas en efectivo según HIES22 (2022):**
- Recibidas del exterior: AUD 367,498.
- De otra isla: 66,608.
- De la misma isla: 7,259.
- Las reciben el **19%** de los hogares. De ellas, el 47% viene de Nueva Zelanda y el 31% de Funafuti.

**HIES16:** el 29% de los hogares recibía remesas, en promedio 910 AUD, con un total de 0.50M.

## 9. Comercio exterior

**Balanza de pagos 2024 (FMI25, % del PIB):**

| Partida | Exportaciones | Importaciones |
|---|---|---|
| Bienes | 0.6 | **61.8** (≈ AUD 52.8M) |
| Servicios | 20.4 | 66.2 |

Ingreso primario:
- Pesca: 44.6.
- Inversión: 17.3.
- Compensación de empleados: 4.8.

Saldo en cuenta corriente: +7.3.

Las exportaciones de bienes son mínimas. Las divisas entran por licencias de pesca, .tv, donaciones y los fondos fiduciarios.

## 10. Empresas

**Empresas públicas (FRR25, 2025): 8.**
- Financieras (2):
  - National Bank of Tuvalu (NBT).
  - Development Bank of Tuvalu (DBT).
- No financieras (6):
  - Tuvalu Post Ltd (TPL).
  - Tuvalu Broadcasting Corp. (TVBC).
  - Tuvalu Maritime Training Institute (TMTI).
  - National Fishing Corp. (NAFICOT).
  - Tuvalu Electricity Corp. (TEC).
  - Tuvalu Telecom Corp. (TTC).
- TEC y TTC pasaron de "public enterprises" a SOEs bajo un régimen distinto.
- Valor agregado de las empresas públicas: AUD 8.6M en 2024 (PIB24).

**Datos faltantes:**
- Número de empresas registradas: **[NO ENCONTRADO]**. No hay registro público con conteos.
- Cooperativas (*fusi*, las cooperativas de tienda o copra de cada isla): **[NO ENCONTRADO]** el número ni sus ventas. Típicamente hay una por isla, pero no está verificado.

**Indicadores del sector privado:**
- Sector privado de mercado: AUD 21.6M de valor agregado en 2024 (PIB24).
- Ganancia de negocios de hogares: 2.0M/año (HIES22).

## 11. Producción de subsistencia

**HIES22 (2022):**
- La autoproducción es el **3% del consumo** y el **5% del ingreso** de los hogares.
- El 78% de los hogares hace alguna actividad primaria: ganado 75%, pesca 17%, agricultura 16%.
- Ingreso por actividad primaria (AUD/año):

| Actividad | AUD |
|---|---|
| Cultivos de subsistencia | 766,274 |
| Ganado de subsistencia | 225,530 |
| Pesca de subsistencia | 325,289 |
| Pesca vendida | 942,446 |
| Artesanía vendida | 737,748 |

**CENSO22:**
- El 19% de los hogares cosechó cultivos.
- El 16.2% cosechó pulaka (taro de pantano) en los últimos 30 días; en islas exteriores, el 33.8%.
- Cerdos: 11,341, en el 71.8% de los hogares.
- Gallinas: 13,986, en el 33.6% de los hogares.

**Otros indicadores:**
- Sector informal de hogares en el PIB 2024: AUD 12.8M (≈15%). Agricultura, ganadería y pesca: 6.6M (PIB24).
- HIES16: el 89.6% de los hogares hacía actividades primarias, y la subsistencia era el 9.8% del gasto.

## Huecos y advertencias

**Datos que faltan:**
- Salario privado medio.
- Número de empresas registradas y de cooperativas *fusi*.
- Pobreza oficial con el HIES 2022.
- Fracción importada del consumo; queda como **[EST]**.
- Datos del Pacific Data Hub (403) y series WDI en USD; el PIB en USD es **[EST]**.

**Inconsistencias entre fuentes:**
- Población: censo 10,632, HIES 10,941 de jure, FMI 9,853 para 2024.
- Remesas: 0.77M según la BoP y 0.44M según el HIES.

**Diferencias de período:**
- Año fiscal: el presupuesto va de julio a junio desde 2024-25. Las cifras del FMI son por año calendario 2024.
- Calibrar contra el PIB 2024 con el HIES 2022 implica una diferencia de 2 años; el PIB nominal creció ~9.5% entre 2022 y 2024.
