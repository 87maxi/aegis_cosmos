# AEGIS Observability Infrastructure

## Overview

Complete observability stack for AEGIS Cosmos Identity Network.

## Components

### 1. Prometheus

Configuration: `prometheus.yml`

```yaml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'cosmos-node'
    static_configs:
      - targets: ['localhost:26657']
    
  - job_name: 'aegis-contracts'
    static_configs:
      - targets: ['localhost:9090']
```

### 2. Alertmanager

Configuration: `alertmanager.yml`

```yaml
global:
  smtp_from: 'alerts@aegis.network'
  smtp_smarthost: 'smtp.aegis.network:587'

route:
  group_by: ['alertname', 'severity']
  group_wait: 30s
  group_interval: 5m
  repeat_interval: 4h
  receiver: 'email-notifications'

receivers:
  - name: 'email-notifications'
    email_configs:
      - to: 'security@aegis.network'
        send_resolved: true
```

### 3. Grafana

Dashboard templates in `docs/observability/grafana/`

## Deployment

### Docker Compose

```yaml
version: '3.8'
services:
  prometheus:
    image: prom/prometheus:latest
    ports:
      - "9090:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml
    
  alertmanager:
    image: prom/alertmanager:latest
    ports:
      - "9093:9093"
    
  grafana:
    image: grafana/grafana:latest
    ports:
      - "3000:3000"
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
```

## Access Points

- **Prometheus**: http://localhost:9090
- **Grafana**: http://localhost:3000
- **Alertmanager**: http://localhost:9093

## Dashboards

1. **Overview Dashboard**: System health, key metrics
2. **Contract Metrics**: Per-contract performance
3. **Security Dashboard**: Security events, threats
4. **IBC Monitor**: Cross-chain activity

## Alerting

### Severity Levels

- **Critical**: Immediate action required
- **Warning**: Investigation needed
- **Info**: For monitoring only

### Alert Routing

```
Critical → Email + PagerDuty
Warning → Email
Info → Slack channel
```

---

*Last Updated: January 2025*
*Version: 1.0*
