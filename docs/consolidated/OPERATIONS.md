# AEGIS Cosmos - Operations & Monitoring

## Observability Overview

Complete observability stack for AEGIS Cosmos Identity Network with Prometheus metrics, Grafana dashboards, and alerting rules.

## Contract-Level Metrics

### Identity Registry Metrics

```prometheus
# HELP aegis_identity_registry_total_registrations Total identity registrations
# TYPE aegis_identity_registry_total_registrations counter
aegis_identity_registry_total_registrations 1250

# HELP aegis_identity_registry_active_dids Active DIDs
# TYPE aegis_identity_registry_active_dids gauge
aegis_identity_registry_active_dids 1180

# HELP aegis_identity_registry_verification_levels Distribution of verification levels
# TYPE aegis_identity_registry_verification_levels histogram
aegis_identity_registry_verification_levels{level="level_1"} 400
aegis_identity_registry_verification_levels{level="level_2"} 350
aegis_identity_registry_verification_levels{level="level_3"} 430
```

### Credential Issuer Metrics

```prometheus
# HELP aegis_credential_issuer_total_issued Total credentials issued
# TYPE aegis_credential_issuer_total_issued counter
aegis_credential_issuer_total_issued 3500

# HELP aegis_credential_issuer_total_revoked Total credentials revoked
# TYPE aegis_credential_issuer_total_revoked counter
aegis_credential_issuer_total_revoked 85

# HELP aegis_credential_issuer_pending_expirations Credentials expiring in next 24h
# TYPE aegis_credential_issuer_pending_expirations gauge
aegis_credential_issuer_pending_expirations 42
```

### Merkle Anchor Metrics

```prometheus
# HELP aegis_merkle_anchor_total_roots Total Merkle roots generated
# TYPE aegis_merkle_anchor_total_roots counter
aegis_merkle_anchor_total_roots 156

# HELP aegis_merkle_anchor_current_root_height Current Merkle tree height
# TYPE aegis_merkle_anchor_current_root_height gauge
aegis_merkle_anchor_current_root_height 10

# HELP aegis_merkle_anchor_total_leaves Total leaves in current tree
# TYPE aegis_merkle_anchor_total_leaves gauge
aegis_merkle_anchor_total_leaves 3500
```

### ZK Verifier Metrics

```prometheus
# HELP aegis_zk_verifier_total_verifications Total ZK proofs verified
# TYPE aegis_zk_verifier_total_verifications counter
aegis_zk_verifier_total_verifications 12500

# HELP aegis_zk_verifier_verification_duration_seconds Duration of proof verification
# TYPE aegis_zk_verifier_verification_duration_seconds histogram
aegis_zk_verifier_verification_duration_seconds_bucket{le="0.1"} 8000
aegis_zk_verifier_verification_duration_seconds_bucket{le="0.5"} 11500
aegis_zk_verifier_verification_duration_seconds_bucket{le="1.0"} 12300
aegis_zk_verifier_verification_duration_seconds_bucket{le="+Inf"} 12500

# HELP aegis_zk_verifier_verification_results Results by type
# TYPE aegis_zk_verifier_verification_results counter
aegis_zk_verifier_verification_results{type="kyc_inclusion",result="valid"} 5000
aegis_zk_verifier_verification_results{type="kyc_inclusion",result="invalid"} 50
aegis_zk_verifier_verification_results{type="age_verification",result="valid"} 3000
aegis_zk_verifier_verification_results{type="age_verification",result="invalid"} 30
```

### IBC Metrics

```prometheus
# HELP aegis_ibc_packets_sent Total IBC packets sent
# TYPE aegis_ibc_packets_sent counter
aegis_ibc_packets_sent 2500

# HELP aegis_ibc_packets_received Total IBC packets received
# TYPE aegis_ibc_packets_received counter
aegis_ibc_packets_received 2485

# HELP aegis_ibc_packets_timeout Total IBC packets timed out
# TYPE aegis_ibc_packets_timeout counter
aegis_ibc_packets_timeout 5

# HELP aegis_ibc_pending_verifications Pending verifications awaiting ack
# TYPE aegis_ibc_pending_verifications gauge
aegis_ibc_pending_verifications 0
```

### Governance Metrics

```prometheus
# HELP aegis_governance_total_proposals Total proposals submitted
# TYPE aegis_governance_total_proposals counter
aegis_governance_total_proposals 45

# HELP aegis_governance_active_proposals Active proposals in voting
# TYPE aegis_governance_active_proposals gauge
aegis_governance_active_proposals 3

# HELP aegis_governance_proposal_votes Vote distribution on proposal
# TYPE aegis_governance_proposal_votes counter
aegis_governance_proposal_votes{proposal_id="12",option="yes"} 1500
aegis_governance_proposal_votes{proposal_id="12",option="no"} 50
aegis_governance_proposal_votes{proposal_id="12",option="abstain"} 10
```

## Infrastructure Metrics

### Cosmos Node Metrics

```prometheus
# HELP cosmos_block_height Current block height
# TYPE cosmos_block_height gauge
cosmos_block_height 1250000

# HELP cosmos_validator_count Active validators
# TYPE cosmos_validator_count gauge
cosmos_validator_count 100

# HELP cosmos_tps Current transactions per second
# TYPE cosmos_tps gauge
cosmos_tps 45.5
```

### Contract Gas Metrics

```prometheus
# HELP aegis_gas_used_per_contract Total gas used by contract
# TYPE aegis_gas_used_per_contract counter
aegis_gas_used_per_contract{contract="aegis-identity-registry"} 125000000
aegis_gas_used_per_contract{contract="aegis-zk-verifier"} 890000000

# HELP aegis_avg_gas_per_tx Average gas per transaction
# TYPE aegis_avg_gas_per_tx gauge
aegis_avg_gas_per_tx{operation="transfer"} 85000
aegis_avg_gas_per_tx{operation="verify_proof"} 450000
```

## Alerting Rules

### Critical Alerts

```yaml
groups:
  - name: aegis-critical
    rules:
      - alert: HighRevocationRate
        expr: rate(aegis_credential_issuer_total_revoked[1h]) > 10
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High credential revocation rate detected"
          description: "Revocation rate: {{ $value }} per hour"

      - alert: ZKVerificationFailureRate
        expr: rate(aegis_zk_verifier_total_verifications{result="invalid"}[1h]) > 100
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High ZK verification failure rate"
          description: "Failure rate: {{ $value }} per hour"

      - alert: IBCTimeoutSpiking
        expr: rate(aegis_ibc_packets_timeout[1h]) > 5
        for: 10m
        labels:
          severity: critical
        annotations:
          summary: "IBC timeout rate spiking"
          description: "Timeouts: {{ $value }} per hour"
```

### Warning Alerts

```yaml
  - name: aegis-warnings
    rules:
      - alert: PendingIBCVerifications
        expr: aegis_ibc_pending_verifications > 10
        for: 15m
        labels:
          severity: warning
        annotations:
          summary: "Pending IBC verifications backlog"
          description: "Backlog: {{ $value }} pending verifications"

      - alert: LowVotingParticipation
        expr: aegis_governance_active_proposals{quorum_met="false"} > 0
        for: 30m
        labels:
          severity: warning
        annotations:
          summary: "Governance proposal low participation"
          description: "Quorum not met for proposal {{ $value }}"
```

## Observability Infrastructure

### Components

#### 1. Prometheus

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

#### 2. Alertmanager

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

#### 3. Grafana

Dashboard templates available in `docs/observability/grafana/`

### Deployment

#### Docker Compose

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

### Access Points

- **Prometheus**: http://localhost:9090
- **Grafana**: http://localhost:3000
- **Alertmanager**: http://localhost:9093

### Dashboards

1. **Overview Dashboard**: System health, key metrics
2. **Contract Metrics**: Per-contract performance
3. **Security Dashboard**: Security events, threats
4. **IBC Monitor**: Cross-chain activity

### Alerting

#### Severity Levels

- **Critical**: Immediate action required
- **Warning**: Investigation needed
- **Info**: For monitoring only

#### Alert Routing

```
Critical → Email + PagerDuty
Warning → Email
Info → Slack channel
```

### Metrics Collection Pipeline

```
[Contracts] --events--> [Node Exporter] --prometheus--> [Time Series DB]
                                           |
                                           v
                                    [Alertmanager]
                                           |
                                           v
                                    [Grafana Dashboards]
```

### Contract Event Exporter

CosmWasm contracts emit events that can be scraped by:
- **cosmos-grpc-exporter**: Direct gRPC scraping
- **prometheus-cosmos-exporter**: Official exporter
- **custom-event-exporter**: AEGIS-specific event processor

---

*Last Updated: January 2025*
*Version: 1.0*
*Author: AEGIS Operations Team*
