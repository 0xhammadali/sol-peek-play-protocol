import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolPeekPlay } from "../target/types/sol_peek_play";
import * as fs from 'fs';
import NodeWallet from "@coral-xyz/anchor/dist/cjs/nodewallet";
import * as bs58 from 'bs58';
import * as dotenv from 'dotenv';
dotenv.config();

describe("sol_peek_play", () => {



  const provider = anchor.AnchorProvider.env();
  const idl = JSON.parse(fs.readFileSync('target/idl/sol_peek_play.json', 'utf-8'));
  const programId = "H9F4Bvwjc8MsnGNNvpMiuU6aYkMdhUBMEagn4gXpUDxD";
  const program = new Program(idl, programId, provider) as Program<SolPeekPlay>;
  const secretKey = bs58.default.decode(process.env.PRIVATE_KEY);
  const addr2 = anchor.web3.Keypair.fromSecretKey(secretKey);
  const addr3 = new anchor.web3.PublicKey("HbqGo7r8ejj8WXQxBuDVt3DSpnxVJhF6g84hGc9gtFLe");
  const addr4 = new anchor.web3.PublicKey("K5TZW53FKKpjYq2zmTBg6DYXZKpXPvYpfjVQ12HUwrw");
  let masterPda: anchor.web3.PublicKey;
  let addressesPda: anchor.web3.PublicKey;
  let gameState: anchor.web3.PublicKey;
  let signer: anchor.web3.Keypair;
  let wallet: NodeWallet;
  let user2: anchor.web3.PublicKey;
  const masterSeed = "master001";
  const addressSeed = "address001";
  const gameSeed = "game001";
  const userSeed = "user_seed";
  before(async () => {
    wallet = provider.wallet as NodeWallet;
    signer = wallet.payer as anchor.web3.Keypair;
    // Derive the PDAs for the master and addresses accounts
    [masterPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(masterSeed)],
      program.programId
    );



    [addressesPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(addressSeed)],
      program.programId
    );
    [gameState] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(gameSeed)],
      program.programId
    );

    [user2] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), signer.publicKey.toBuffer()], program.programId
    );

    // Log the derived PDAs for master and addresses
    console.log("Master PDA (Public Key):", masterPda.toBase58());
    console.log("Addresses PDA (Public Key):", addressesPda.toBase58());
  });


  it("Initializes the program, set sol all time High detail, and logs account details", async () => {
    const decimals = 8;
    const solAllTimeHighFloat = 293.31;
    const multiplier = 10 ** decimals;
    const solAllTimeHighInteger = Math.floor(solAllTimeHighFloat * multiplier);
    const solAllTimeHighBN = new anchor.BN(solAllTimeHighInteger);
    try {
      const tx = await program.methods
        .initialize(solAllTimeHighBN)
        .accounts({
          master: masterPda,
          addresses: addressesPda,
          gameState: gameState,
          signer: signer.publicKey,
          feedAccount: new anchor.web3.PublicKey("99B2bTijsU6f1GCT73HmdR7HCFFjGMBcPZY6jZ96ynrR"),
          chainlinkProgram: new anchor.web3.PublicKey("HEvSKofvBgfaexv23kMabbYqxasxU3mQ4ibBMEmJWHny"),
          systemProgram: anchor.web3.SystemProgram.programId,
        } as any)
        .rpc();

      console.log("Transaction signature:", tx);

      const masterData = await program.account.master.fetch(masterPda);
      const addressesData = await program.account.addresses.fetch(addressesPda);

      console.log("Master Account Data:", {
        end_sec: masterData.endSec.toString(),
        start_sec: masterData.startSec.toString(),
        deposit_amount: masterData.depositAmount.toString(),
        owner: masterData.owner.toBase58(),
        total_deposited: masterData.totalDeposited.toString(),
        pot_amount: masterData.potAmount.toString(),
        winner_announced: masterData.winnerAnnounced,
        gas_fee: masterData.gasFee.toString(),
      });

      console.log("Addresses Account Data:", {
        addr1: addressesData.addr1.map((addr: any) => ({
          address: addr.address.toBase58(),
          claimable: addr.claimable.toString(),
          percentage: addr.per.toString(),
        })),
        addr2: addressesData.addr2.toBase58(),
        addr3: addressesData.addr3.toBase58(),
        addr4: addressesData.addr4.toBase58(),
      });
    } catch (err) {
      console.error("Error initializing program:", err);
    }
  });

  it("Testing Deposit feature", async () => {
    const depositAmount = new anchor.BN(100_000_000); // 10000000 lamports
    const tx = await program.methods.deposit(depositAmount)
      .accounts({
        master: masterPda,
        addresses: addressesPda,
        user: user2,
        buyer: signer.publicKey,
        addr2: addr2.publicKey,
        addr3: addr3,
        addr4: addr4,
        systemProgram: anchor.web3.SystemProgram.programId,
      }).signers([signer]).rpc({ skipPreflight: true });

    await program.provider.connection.confirmTransaction(tx, 'finalized');

    console.log("Transaction signature for deposit:", tx);
  });

  it("Testing Claim feature", async () => {
    const depositId = 1;
    const tx = await program.methods.claimUserDeposit(depositId)
      .accounts({
        master: masterPda,
        user: user2,
        claimer: signer.publicKey
      }).signers([signer]).rpc({ skipPreflight: true });
    await program.provider.connection.confirmTransaction(tx, 'finalized');
    console.log("Transaction signature for claim:", tx);
  });
  //TODO: Closing this test for now
  // it("Testing Start new game feature (will execute when the sol will hit next time high)", async () => {
  //   const timer = new anchor.BN(Math.floor(Date.now() / 1000));
  //   let tx = await program.methods.startNewGame(timer)
  //     .accounts({
  //       master: masterPda,
  //       addresses: addressesPda,
  //       gameState: gameState,
  //       authority: signer.publicKey,
  //       addr2: addr2.publicKey,
  //       feedAccount: new anchor.web3.PublicKey("99B2bTijsU6f1GCT73HmdR7HCFFjGMBcPZY6jZ96ynrR"),
  //       chainlinkProgram: new anchor.web3.PublicKey("HEvSKofvBgfaexv23kMabbYqxasxU3mQ4ibBMEmJWHny"),
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     }).signers([signer]).rpc({ skipPreflight: true });

  //   await program.provider.connection.confirmTransaction(tx, 'finalized');

  //   console.log("Transaction signature for startNewGame:", tx);
  // });

});
