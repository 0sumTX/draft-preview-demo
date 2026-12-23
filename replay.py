"""Compare a single mock swap in two fresh LiteSVM instances. Requires solders==0.29.0."""
import hashlib
import json
from pathlib import Path
import struct
import sys

from solders.account import Account
from solders.instruction import AccountMeta, Instruction
from solders.litesvm import LiteSVM
from solders.message import Message
from solders.pubkey import Pubkey
from solders.transaction import Transaction
from solders.transaction_metadata import FailedTransactionMetadata

INPUT, MINIMUM = 1_000, 980
PROGRAM, LEDGER, PAYER = (Pubkey.from_bytes(bytes([i]) * 32) for i in (1, 2, 3))
# USDC trader/pool, then USDT pool/trader/fee vault. All units are synthetic.
BEFORE = struct.pack("<5Q", INPUT, 0, 1_000, 0, 0)


def replay(path):
    binary = Path(path).read_bytes()
    svm = LiteSVM().with_sigverify(False)
    svm.add_program(PROGRAM, binary)
    svm.set_account(PAYER, Account(10_000_000, b"", Pubkey.default()))
    svm.set_account(LEDGER, Account(10_000_000, BEFORE, PROGRAM))
    ix = Instruction(PROGRAM, struct.pack("<Q", MINIMUM), [AccountMeta(LEDGER, False, True)])
    message = Message.new_with_blockhash([ix], PAYER, svm.latest_blockhash())
    result = svm.send_transaction(Transaction.new_unsigned(message))
    if isinstance(result, FailedTransactionMetadata):
        raise ValueError(f"Swap failed in {path}: {result.err()}")

    after = svm.get_account(LEDGER)
    if after is None or after.owner != PROGRAM:
        raise ValueError(f"Missing or invalid ledger in {path}")
    spent, received, reserve, payout, fee = struct.unpack("<5Q", after.data)
    if (spent, received, reserve) != (0, INPUT, 0) or payout + fee != 1_000 or payout < MINIMUM:
        raise ValueError(f"Invalid settlement in {path}")
    return {
        "sha256": hashlib.sha256(binary).hexdigest(),
        "success": True,
        "trader_usdt": payout,
        "fee_usdt": fee,
        "cu": result.compute_units_consumed(),
    }


def compare(base_path, candidate_path):
    base = replay(base_path)
    # The fixture requires a single 50 bps fee. Two equally wrong builds cannot pass.
    if (base["trader_usdt"], base["fee_usdt"]) != (995, 5):
        raise ValueError("Base settlement violates the single-fee rule")
    candidate = replay(candidate_path)
    changed = any(candidate[k] != base[k] for k in ("trader_usdt", "fee_usdt"))
    return {
        "status": "changed" if changed else "matched",
        "input_usdc": INPUT,
        "minimum_usdt": MINIMUM,
        "base": base,
        "candidate": candidate,
    }


if __name__ == "__main__":
    try:
        if len(sys.argv) != 3:
            raise ValueError("Usage: python3 replay.py BASE.so CANDIDATE.so")
        report = compare(*sys.argv[1:])
    except Exception as error:
        print(json.dumps({"status": "incomplete", "error": str(error)}))
        sys.exit(2)
    print(json.dumps(report))
    sys.exit(1 if report["status"] == "changed" else 0)
