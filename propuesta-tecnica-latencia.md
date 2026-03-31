# Propuesta técnica para reto de latencia sub-1 ms

## 1) Objetivo del sistema

Diseñar e implementar un sistema de respuesta inmediata que:

- Escuche estímulos de forma permanente.
- Devuelva una respuesta fija (por ejemplo, `respuesta`) al recibir un estímulo.
- Mida la latencia end-to-end entre el envío del estímulo y la recepción de la respuesta.
- Alcance una latencia objetivo **menor a 1 ms** en entorno local y controlado.

## 2) Definición de éxito y métricas

Para evitar ambiguedades, el éxito se define con métricas percentilares, no solo con promedios.

### Métricas obligatorias

- **Latencia p50** (mediana).
- **Latencia p95**.
- **Latencia p99**.
- **Latencia máxima observada**.
- **Jitter** (variación de latencia entre muestras consecutivas).
- **Throughput** sostenido durante la prueba.

### Criterio de aprobación recomendado

- p50 < 0.5 ms
- p95 < 0.8 ms
- p99 < 1.0 ms
- Sin outliers repetitivos mayores a 2 ms

> Nota: En sistemas operativos generalistas, lograr p99 < 1 ms de forma estable requiere control riguroso del entorno y optimización del camino crítico.

## 3) Arquitectura propuesta (orientada a latencia mínima)

La arquitectura prioriza minimizar saltos, copias, serialización y bloqueos.

```mermaid
flowchart LR
  stimulusClient[StimulusClient] -->|"estimulo"| lowLatencyListener[LowLatencyListener]
  lowLatencyListener --> minimalParser[MinimalParser]
  minimalParser --> responseDispatcher[ResponseDispatcher]
  responseDispatcher --> prebuiltResponse[PrebuiltResponseBuffer]
  prebuiltResponse -->|"respuesta"| stimulusClient
  prebuiltResponse --> metricsModule[MetricsModule]
```



### Componentes

- **StimulusClient**: genera estímulos y recibe respuestas; incluye timestamp de envío.
- **LowLatencyListener**: servidor residente, de proceso único, event-driven y no bloqueante.
- **MinimalParser**: parseo mínimo del protocolo (mensajes cortos y fijos).
- **ResponseDispatcher**: tabla en memoria para respuesta O(1).
- **PrebuiltResponseBuffer**: respuesta preconstruida para evitar asignaciones repetidas.
- **MetricsModule**: captura y agrega latencias de alta resolución.

## 4) Decisiones técnicas clave

### Transporte y topología

- **Primera opción**: Unix Domain Socket (misma máquina) por menor overhead que TCP.
- **Alternativa**: loopback TCP (`127.0.0.1`) si se necesita mayor portabilidad.
- Evitar red externa, proxies, balanceadores y cualquier salto adicional en el baseline.

### Lenguaje y runtime

- **Opción principal**: Rust (o C/C++) por control de memoria, rendimiento predecible y bajo overhead.
- Evitar runtimes con pausas de GC en el camino crítico (si se usan, acotar asignaciones al mínimo).

### Protocolo de mensaje

- Formato binario mínimo y fijo (payload pequeño).
- Evitar JSON/XML en el hot path de la medición inicial.
- Reusar buffers y evitar copias innecesarias.

### Modelo de concurrencia

- Event loop de un solo hilo para baseline (menos contexto y locking).
- Escalar a múltiples workers solo si throughput lo exige, manteniendo la ruta crítica simple.

## 5) Diseño del camino crítico (hot path)

Flujo objetivo por solicitud:

1. Leer bytes del socket.
2. Validar encabezado mínimo del mensaje.
3. Identificar comando/estímulo.
4. Retornar buffer de respuesta ya preparado.
5. Registrar timestamps para métricas.

Principios de optimización:

- Cero I/O de disco en la ruta crítica.
- Cero logs síncronos por mensaje.
- Cero asignaciones dinámicas evitables por request.
- Cero llamadas bloqueantes.

## 6) Estrategia de implementación por fases

### Fase 1: Baseline funcional

- Implementar listener permanente.
- Recibir `estimulo` y responder `respuesta`.
- Verificar funcionalidad con un cliente de prueba simple.

### Fase 2: Instrumentación de latencia

- Medir tiempo con reloj monotónico de alta resolución (`clock_gettime` monotonic/raw o equivalente).
- Medición en cliente (round-trip real) y, opcionalmente, timestamps internos en servidor.
- Exportar percentiles y distribución de latencias.

### Fase 3: Optimización dirigida por datos

- Afinidad de CPU para cliente y servidor.
- Warm-up previo a la prueba (evitar sesgo de cold start).
- Ajustes de socket/buffer y reducción de copias.
- Desactivar trabajo accesorio en runtime (telemetría pesada, logs detallados).

### Fase 4: Validación y repetibilidad

- Ejecutar pruebas por lotes (N alto) en múltiples corridas.
- Reportar p50/p95/p99/max, jitter y desviación estándar.
- Comparar resultados baseline vs optimizado.

## 7) Metodología de medición

## Alcance de medición

Se medirá **end-to-end**:

- `t_envio`: instante justo antes de enviar estímulo.
- `t_recepcion`: instante al recibir completamente la respuesta.
- `latencia = t_recepcion - t_envio`.

### Recomendaciones para evitar mediciones sesgadas

- Usar reloj monotónico (no wall clock).
- Hacer warm-up (por ejemplo, 10k requests).
- Medir en bloques grandes (por ejemplo, 100k o 1M requests).
- Separar modo benchmark de modo desarrollo.
- Ejecutar con baja carga del sistema y procesos de fondo mínimos.

### Formato de reporte sugerido

- Tabla por corrida con: p50, p95, p99, max, mean, stddev, throughput.
- Histograma de latencias (opcional pero recomendable).
- Resumen comparativo de mejoras por fase.

## 8) Riesgos técnicos y mitigaciones

- **Riesgo: medición incorrecta de latencia real**
  - Mitigación: usar medición round-trip en cliente + reloj monotónico + metodología repetible.
- **Riesgo: variabilidad por scheduler/OS**
  - Mitigación: CPU pinning, governor de rendimiento, aislamiento de procesos durante benchmark.
- **Riesgo: optimización prematura sin evidencia**
  - Mitigación: perfilar primero, optimizar después, medir impacto de cada cambio.
- **Riesgo: sobrecarga por serialización/protocolo**
  - Mitigación: protocolo binario mínimo y mensajes fijos en baseline.
- **Riesgo: regresiones al escalar concurrencia**
  - Mitigación: mantener baseline simple y escalar gradualmente con pruebas de regresión.

## 9) Plan de entrega del reto

### Entregables mínimos

- Documento técnico (este archivo) con decisiones justificadas.
- Implementación ejecutable de cliente y servidor.
- Script o comando de benchmark reproducible.
- Evidencia de resultados con percentiles.

### Checklist de validación

- El listener permanece activo y acepta estímulos continuamente.
- Cada estímulo genera una respuesta correcta.
- La latencia se mide end-to-end de forma consistente.
- Se reportan p50, p95, p99, max y jitter.
- Existe al menos una corrida donde p99 sea cercano o menor a 1 ms en entorno controlado.
- Se documentan condiciones de prueba (hardware, SO, carga, versión).

## 10) Extensiones opcionales (si hay tiempo)

- Comparar Unix Domain Socket vs TCP loopback.
- Probar protocolo binario vs JSON para cuantificar overhead.
- Añadir dashboard de métricas en tiempo real (sin afectar benchmark principal).
- Incorporar pruebas de resiliencia (ráfagas y degradación controlada).

## 11) Conclusión

La estrategia propuesta prioriza una arquitectura simple, local, medible y optimizable por evidencia. Con un camino crítico minimalista, medición robusta y ajustes de entorno, es factible acercarse o alcanzar latencias sub-1 ms en escenarios controlados, cumpliendo el objetivo académico del reto.