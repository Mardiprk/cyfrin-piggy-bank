import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Piggy } from "../target/types/piggy";
import { assert } from "chai";

describe("piggy", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Piggy as Program<Piggy>;
  const payer = provider.wallet;

  const [lockPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("lock"), payer.publicKey.toBuffer()],
    program.programId
  );

  it("locks SOL into the piggy bank", async () => {
    const amount = new anchor.BN(1_000_000); // 0.001 SOL
    const now = Math.floor(Date.now() / 1000);
    const exp = new anchor.BN(now + 5);

    const tx = await program.methods
      .lock(amount, exp)
      .accounts({
        payer: payer.publicKey,
        lock: lockPda,
        dst: payer.publicKey, // ✅ SAME dst
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

      console.log(`https://solscan.io/tx/${tx}?cluster=devnet`);
  });

  it("unlocks SOL after expiration", async () => {
    await new Promise((resolve) => setTimeout(resolve, 6000));

    const balanceBefore = await provider.connection.getBalance(
      payer.publicKey
    );

    const tx = await program.methods
      .unlock()
      .accounts({
        payer: payer.publicKey,
        lock: lockPda,
        dst: payer.publicKey, // ✅ MUST MATCH
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const balanceAfter = await provider.connection.getBalance(
      payer.publicKey
    );

    assert.isAbove(balanceAfter, balanceBefore);
    console.log(`https://solscan.io/tx/${tx}?cluster=devnet`);

  });
});


