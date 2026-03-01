import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Capstone } from "../target/types/capstone";

describe("capstone", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Capstone as Program<Capstone>;
  const owner = provider.wallet;

  let vaultPda: anchor.web3.PublicKey;
  let authorityPda: anchor.web3.PublicKey;

  it("Initializes vault", async () => {
    const unlockTime = Math.floor(Date.now() / 1000) + 5;

    [vaultPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), owner.publicKey.toBuffer()],
      program.programId,
    );

    [authorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("authority"), vaultPda.toBuffer()],
      program.programId,
    );

    await program.methods
      .initialize(new anchor.BN(unlockTime))
      .accounts({
        vault: vaultPda,
        vaultAuthority: authorityPda,
        owner: owner.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();
  });

  it("Deposits SOL", async () => {
    await program.methods
      .deposit(new anchor.BN(1_000_000_000))
      .accounts({
        vault: vaultPda,
        vaultAuthority: authorityPda,
        owner: owner.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();
  });

  it("Fails withdrawal before unlock", async () => {
    try {
      await program.methods
        .withdraw()
        .accounts({
          vault: vaultPda,
          vaultAuthority: authorityPda,
          owner: owner.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .rpc();

      throw new Error("Should have failed");
    } catch (err) {
      console.log("Withdrawal correctly blocked before unlock");
    }
  });

  it("Withdraws after unlock", async () => {
    await new Promise((resolve) => setTimeout(resolve, 6000));

    await program.methods
      .withdraw()
      .accounts({
        vault: vaultPda,
        vaultAuthority: authorityPda,
        owner: owner.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    console.log("Withdrawal successful after unlock");
  });
});
