# Benchmark Ping-Pong: Unix Domain Socket vs TCP Loopback

## 1) Objetivo

Definir un benchmark reproducible para comparar latencia de ida y vuelta (round-trip) entre:

- `Unix Domain Socket (UDS)` local.
- `TCP loopback` sobre `127.0.0.1`.

El criterio principal de decisión será **p99** y la **estabilidad** (jitter), en línea con el objetivo sub-1 ms del reto.

## 2) Alineación con la propuesta técnica principal

Este benchmark hereda los principios de `propuesta-tecnica-latencia.md`:

- Medición end-to-end en cliente.
- Camino crítico mínimo (sin logs por request, sin I/O de disco).
- Entorno local y controlado.
- Comparación justa: cambiar solo un factor por experimento.

## 3) Hipótesis de trabajo

- H1: `UDS` tendrá menor overhead que `TCP loopback` en la misma máquina.
- H2: `TCP loopback` puede acercarse al rendimiento de UDS con ajustes adecuados y payload pequeño.
- H3: El resultado final debe decidirse por **p99 estable entre corridas**, no solo por promedio.

## 4) Diseño experimental

### Escenarios

- **Escenario A (UDS):** cliente y servidor locales usando `UnixStream/UnixListener`.
- **Escenario B (TCP loopback):** cliente y servidor locales usando `TcpStream/TcpListener` en `127.0.0.1`.

### Regla de comparabilidad

El único cambio permitido entre escenarios es el transporte. Debe mantenerse constante:

- mismo payload,
- mismo patrón ping-pong (1 request -> 1 response),
- misma lógica de servidor,
- misma máquina y misma ventana temporal de pruebas,
- mismo volumen de requests.

### Secuencia de prueba por escenario

1. Iniciar servidor.
2. Ejecutar warm-up (no contabilizado).
3. Ejecutar N requests medidos.
4. Guardar latencias y throughput.
5. Repetir corrida varias veces.

## 5) Métricas y criterio de éxito

### Métricas obligatorias

- `p50`
- `p95`
- `p99` (métrica principal)
- `max`
- `jitter` (variabilidad entre muestras/corridas)
- `throughput` (requests/s)

### Criterio principal (decisión)

Gana el transporte con:

1. menor `p99` en la mediana de corridas, y
2. menor dispersión del `p99` entre corridas (estabilidad).

### Criterio secundario

- menor tasa de outliers (> 2 ms),
- mejor relación latencia/throughput sin degradar p99.

## 6) Condiciones de control para reducir sesgo

- Usar reloj monotónico de alta resolución.
- Ejecutar warm-up antes de cada corrida.
- Sin logs por request durante benchmark.
- Carga de sistema baja y consistente.
- Misma afinidad de CPU para ambos escenarios (si se aplica pinning).
- Misma configuración de compilación (`release`) para UDS y TCP.

## 7) Parámetros sugeridos de benchmark

- Tamaño de payload: 8 a 32 bytes.
- Warm-up: 10,000 requests.
- Medición por corrida: 100,000 requests.
- Número de corridas por escenario: 7 a 10.
- Timeout por operación: fijo e igual en ambos escenarios.

> Ajustar N si el equipo es limitado, pero manteniendo simetría entre UDS y TCP.

## 8) Diagrama del experimento

```mermaid
flowchart LR
  stimulusClient[StimulusClient] -->|"ping"| udsServer[UdsServer]
  stimulusClient -->|"ping"| tcpServer[TcpLoopbackServer]
  udsServer -->|"pong"| stimulusClient
  tcpServer -->|"pong"| stimulusClient
  stimulusClient --> udsMetrics[UdsMetricsP99Jitter]
  stimulusClient --> tcpMetrics[TcpMetricsP99Jitter]
  udsMetrics --> compareP99[CompareP99Stability]
  tcpMetrics --> compareP99
  compareP99 --> decisionNode[TransportDecision]
```



## 9) Formato de reporte

## Tabla por corrida (por transporte)

Campos mínimos:

- corrida_id
- p50_us
- p95_us
- p99_us
- max_us
- jitter_us
- throughput_rps

## Resumen consolidado

Para cada transporte:

- mediana de p99,
- desviación de p99 entre corridas,
- mejor y peor corrida,
- tasa de outliers > 2 ms.

## Conclusión técnica

Plantilla recomendada:

1. Resultado principal por p99.
2. Estabilidad observada (jitter y dispersión).
3. Impacto en throughput.
4. Decisión final para el reto (UDS o TCP loopback), con justificación.

## 10) Criterio de aceptación para el reto sub-1 ms

Se considera cumplido en el transporte elegido cuando:

- `p99 < 1.0 ms` de forma consistente (no solo en una corrida aislada),
- jitter controlado y sin outliers recurrentes,
- resultados reproducibles en corridas consecutivas bajo el mismo entorno.

## 11) Riesgos y mitigaciones del benchmark

- **Riesgo: comparación injusta por diferencias de implementación**
  - Mitigación: misma lógica en ambos escenarios; cambiar solo transporte.
- **Riesgo: ruido del sistema operativo**
  - Mitigación: corridas múltiples, mediana de resultados y ambiente controlado.
- **Riesgo: sesgo por cold start**
  - Mitigación: warm-up fijo antes de medir.
- **Riesgo: conclusiones por promedio**
  - Mitigación: priorizar p99 y dispersión.

## 12) Próximo paso

Implementar el ejecutable de benchmark en Rust y producir un primer reporte comparativo con tablas de resultados reales UDS vs TCP loopback.