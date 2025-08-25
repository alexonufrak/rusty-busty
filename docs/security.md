# Security Documentation

## Threat Model

### Assumptions
- **Hostile Guest OS**: The guest VM may be compromised or intentionally malicious
- **Physical Access**: Attackers may obtain snapshot files from disk
- **Network Exposure**: Snapshot files may be transmitted over untrusted networks
- **No Guest Cooperation**: Guest OS cannot be trusted to assist with operations

### Threats

#### T1: VM Escape
**Description**: Malicious guest attempts to break out of virtualization boundary  
**Severity**: Critical  
**Mitigations**:
- KVM provides hardware-enforced isolation via Intel VT-x/AMD-V
- Minimal device emulation reduces attack surface
- No shared memory between host and guest
- All operations performed from host side

#### T2: Snapshot Data Exposure
**Description**: Attacker obtains and reads snapshot file  
**Severity**: High  
**Mitigations**:
- AES-256-XTS encryption for all snapshot data
- Strong key derivation with Argon2id
- Random salt per snapshot prevents rainbow tables
- No plaintext metadata in encrypted files

#### T3: Memory Disclosure
**Description**: Sensitive data leaked from VM memory  
**Severity**: High  
**Mitigations**:
- Encrypted snapshots at rest
- Memory cleared after decryption
- No swap usage for decrypted data
- Mlock() for sensitive memory regions

#### T4: Replay Attacks
**Description**: Attacker restores old snapshot to revert security patches  
**Severity**: Medium  
**Mitigations**:
- Timestamp in snapshot metadata
- Optional snapshot expiration
- User warning for old snapshots

#### T5: Password Attacks
**Description**: Attacker attempts to brute-force snapshot password  
**Severity**: Medium  
**Mitigations**:
- Argon2id with high memory cost (64MB)
- Multiple iterations slow down attacks
- Salt prevents precomputation

## Cryptographic Design

### Encryption Scheme
```
Password → Argon2id → Key → AES-256-XTS → Encrypted Snapshot
```

### Algorithm Selection Rationale

#### AES-256-XTS
- **Why XTS**: Designed for disk encryption, handles large data efficiently
- **Why 256-bit**: Maximum security, negligible performance difference
- **Implementation**: Hardware acceleration via AES-NI when available

#### Argon2id
- **Why Argon2**: Winner of Password Hashing Competition
- **Why id variant**: Resistant to both side-channel and GPU attacks
- **Parameters**:
  ```
  Memory: 64MB (prevents GPU acceleration)
  Time: 2 iterations (balanced security/speed)
  Parallelism: 4 threads (modern CPU utilization)
  ```

### Random Number Generation
- Uses OS cryptographic RNG (`/dev/urandom` on Linux)
- Generates unique 32-byte salt per snapshot
- Never reuses nonces or salts

## Implementation Security

### Memory Safety
- **Rust Language**: Prevents buffer overflows, use-after-free
- **No Unsafe Code**: In security-critical paths
- **Zeroization**: Sensitive data cleared on drop

### Error Handling
- No sensitive data in error messages
- Constant-time password verification
- Same error for wrong password vs corrupted file

### File Permissions
```bash
# Snapshots created with restrictive permissions
-rw------- 1 user user 2.1G snapshot.bin
```

## Operational Security

### Password Requirements
- **Minimum Length**: 12 characters recommended
- **Complexity**: Not enforced (user responsibility)
- **Storage**: Never stored, only used for key derivation

### Secure Usage Guidelines

#### DO:
- Use strong, unique passwords for each VM
- Store snapshots on encrypted filesystems
- Verify snapshot integrity after transfer
- Keep snapshots in secure locations
- Rotate old snapshots regularly

#### DON'T:
- Share snapshot passwords
- Store passwords with snapshots
- Use predictable passwords
- Leave snapshots on shared systems
- Transmit snapshots over HTTP

## Compliance Considerations

### Standards Alignment
- **FIPS 140-2**: AES-256 approved algorithm
- **NIST SP 800-132**: Password-based key derivation
- **Common Criteria**: Follows secure development practices

### Audit Trail
- Snapshot creation logged with timestamp
- Failed decryption attempts logged
- No sensitive data in logs

## Known Limitations

### Not Protected Against:
1. **Host Compromise**: If host OS is compromised, all bets are off
2. **Physical Memory Attacks**: Cold boot, DMA attacks on running VM
3. **Timing Attacks**: Some timing variations in error paths
4. **Insider Threats**: Users with legitimate passwords

### Security Trade-offs:
1. **Performance vs Security**: Chose fast XTS over authenticated GCM
2. **Usability vs Security**: Password-based instead of key files
3. **Compatibility vs Security**: Standard formats for portability

## Vulnerability Reporting

Found a security issue? Please report privately to:
- Create a private security advisory on GitHub
- Include: Description, impact, steps to reproduce
- Allow 90 days for fix before public disclosure

## Security Checklist

### For Developers:
- [ ] Run `cargo audit` before releases
- [ ] Update dependencies regularly
- [ ] Review unsafe code blocks
- [ ] Test with malicious inputs
- [ ] Verify constant-time operations

### For Users:
- [ ] Use strong passwords (>16 characters)
- [ ] Encrypt snapshot storage location
- [ ] Restrict file permissions
- [ ] Monitor for unauthorized access
- [ ] Test restore procedures

## Future Enhancements

### Planned Security Features:
1. **Hardware Security Module (HSM)** support for key storage
2. **Authenticated Encryption** (AES-GCM) option
3. **Multi-factor Authentication** for snapshot access
4. **Integrity Verification** with digital signatures
5. **Secure Deletion** of old snapshots

## Security Updates

| Version | Date | Description |
|---------|------|-------------|
| 0.1.0 | 2024 | Initial security implementation |

## References

- [NIST SP 800-38E](https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication800-38e.pdf): XTS-AES Mode
- [Argon2 RFC 9106](https://www.rfc-editor.org/rfc/rfc9106.html): Memory-Hard Key Derivation
- [KVM Security](https://www.linux-kvm.org/page/Security): Kernel Virtual Machine Security
- [rust-vmm Security](https://github.com/rust-vmm/community/blob/master/SECURITY.md): Rust VMM Security Policy