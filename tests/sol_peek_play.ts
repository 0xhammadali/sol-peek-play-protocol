import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolPeekPlay } from "../target/types/sol_peek_play";
import * as fs from 'fs';
import NodeWallet from "@coral-xyz/anchor/dist/cjs/nodewallet";
import * as bs58 from 'bs58';
import * as dotenv from 'dotenv';
import {ComputeBudgetProgram} from "@solana/web3.js";
import { assert } from 'chai';
dotenv.config();

describe("sol_peek_play", () => {



  const provider = anchor.AnchorProvider.env();
  const idl = JSON.parse(fs.readFileSync('target/idl/sol_peek_play.json', 'utf-8'));
  const programId = "6z5XKxvQ1PM7U6DcAFKmKnoqpUTZaWhdMJuE6hWHM2B5";
  const program = new Program(idl, programId, provider) as Program<SolPeekPlay>;

  const secretKey2 = bs58.default.decode(process.env.PRIVATE_KEY1);
  const secretKey3 = bs58.default.decode(process.env.PRIVATE_KEY2);
  const secretKey4 = bs58.default.decode(process.env.PRIVATE_KEY3);

  const PrimaryStakeHolderA = anchor.web3.Keypair.fromSecretKey(secretKey2);//Stakeholder
  const PrimaryStakeHolderB = anchor.web3.Keypair.fromSecretKey(secretKey3);//Stakeholder
  const PrimaryStakeHolderC = anchor.web3.Keypair.fromSecretKey(secretKey4);//Stakeholder
  let depositer1 = new anchor.web3.Keypair();//Depositer
  let depositer2 = new anchor.web3.Keypair();//Depositer
  let depositer3 = new anchor.web3.Keypair();//Depositer
  let depositer4 = new anchor.web3.Keypair();//Depositer 
  let masterPda: anchor.web3.PublicKey;
  let addressesPda: anchor.web3.PublicKey;
  let gameState: anchor.web3.PublicKey;
  let signer: anchor.web3.Keypair;
  let wallet: NodeWallet;
  let stakeholderA: anchor.web3.Keypair;
  let stakeholderB: anchor.web3.Keypair;
  let signerPda1: anchor.web3.PublicKey;
  let depositerPda1: anchor.web3.PublicKey;
  let depositerPda2: anchor.web3.PublicKey;
  let depositerPda3: anchor.web3.PublicKey;
  let depositerPda4: anchor.web3.PublicKey;
  let PrimaryStakeHolderAPda: anchor.web3.PublicKey;
  let PrimaryStakeHolderBPda: anchor.web3.PublicKey;
  let PrimaryStakeHolderCPda: anchor.web3.PublicKey;
  let stakeholderAPda: anchor.web3.PublicKey;
  let stakeholderBPda: anchor.web3.PublicKey;
  const masterSeed = "master001";
  const addressSeed = "address001";
  const gameSeed = "game001";
  const userSeed = "user_seed";
  before(async () => {
    wallet = provider.wallet as NodeWallet;
    signer = wallet.payer as anchor.web3.Keypair;
    console.log("PrimaryStakeHolderA", PrimaryStakeHolderA.publicKey.toBase58());
    console.log("PrimaryStakeHolderB", PrimaryStakeHolderB.publicKey.toBase58());
    console.log("PrimaryStakeHolderC", PrimaryStakeHolderC.publicKey.toBase58());

    const tx = new anchor.web3.Transaction();
    stakeholderA = anchor.web3.Keypair.generate();
    stakeholderB = anchor.web3.Keypair.generate();

    tx.add(
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: PrimaryStakeHolderA.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: PrimaryStakeHolderB.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: PrimaryStakeHolderC.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: stakeholderA.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: stakeholderB.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: depositer1.publicKey,
        lamports: 1 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: depositer2.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: depositer3.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: depositer4.publicKey,
        lamports: 0.01 * anchor.web3.LAMPORTS_PER_SOL,
      }),
    );

    await anchor.web3.sendAndConfirmTransaction(provider.connection, tx, [signer]);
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

    [signerPda1] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), signer.publicKey.toBuffer()], program.programId
    );
    [depositerPda1] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), depositer1.publicKey.toBuffer()], program.programId
    );
    [depositerPda2] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), depositer2.publicKey.toBuffer()], program.programId
    );
    [depositerPda3] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), depositer3.publicKey.toBuffer()], program.programId
    );
    [depositerPda4] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), depositer4.publicKey.toBuffer()], program.programId
    );


    [PrimaryStakeHolderAPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), PrimaryStakeHolderA.publicKey.toBuffer()], program.programId
    );
    [PrimaryStakeHolderBPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), PrimaryStakeHolderB.publicKey.toBuffer()], program.programId
    );
    [PrimaryStakeHolderCPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), PrimaryStakeHolderC.publicKey.toBuffer()], program.programId
    );
    [stakeholderAPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), stakeholderA.publicKey.toBuffer()], program.programId
    );
    [stakeholderBPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), stakeholderB.publicKey.toBuffer()], program.programId
    );
    // Log the derived PDAs for master and addresses
    console.log("Master PDA (Public Key):", masterPda.toBase58());
    console.log("Addresses PDA (Public Key):", addressesPda.toBase58());
  });


  it("Initializes the program, set sol all time High detail, and logs account details", async () => {
    const decimals = 8;
    const solAllTimeHighFloat = 300.01;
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
        referral_amount: masterData.referralAmount.toString(),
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


  it("Depositer 1 with 0.1 sol", async () => {
    const depositAmount = new anchor.BN(100_000_000);

    const tx = await program.methods
      .deposit(new anchor.BN(depositAmount))
      .accounts({
        master: masterPda,
        userPda: depositerPda1,
        addresses: addressesPda,
        gameState: gameState,
        addr2: PrimaryStakeHolderA.publicKey,
        addr3: PrimaryStakeHolderB.publicKey,
        addr4: PrimaryStakeHolderC.publicKey,
        topDepositor0: null,
        topDepositor1: null,
        topDepositor2: null,
        buyer: depositer1.publicKey,
        feedAccount: new anchor.web3.PublicKey("99B2bTijsU6f1GCT73HmdR7HCFFjGMBcPZY6jZ96ynrR"),
        chainlinkProgram: new anchor.web3.PublicKey("HEvSKofvBgfaexv23kMabbYqxasxU3mQ4ibBMEmJWHny"),
        systemProgram: anchor.web3.SystemProgram.programId,
      }).signers([depositer1]).rpc({ skipPreflight: true });

    await program.provider.connection.confirmTransaction(tx, 'finalized');

    console.log("Depositer 1 Deposit transaction signature:", tx);

  });
  // it("Depositer 2 with 0.2 sol", async () => {
  //   const depositAmount = new anchor.BN(200_000_000); // 30000000 lamports

  //   const tx = await program.methods
  //     .deposit(new anchor.BN(depositAmount))
  //     .accounts({
  //       master: masterPda,
  //       userPda: depositerPda2,
  //       addresses: addressesPda,
  //       addr2: PrimaryStakeHolderA.publicKey,
  //       addr3: PrimaryStakeHolderB.publicKey,
  //       addr4: PrimaryStakeHolderC.publicKey,
  //       buyer: depositer2.publicKey,
  //       topDepositor0: null,
  //       topDepositor1: null,
  //       topDepositor2: null,
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     }).signers([depositer2]).rpc({ skipPreflight: true });

  //   await program.provider.connection.confirmTransaction(tx, 'finalized');

  //   console.log("Depositer 2 Deposit transaction signature:", tx);

  // });

  // it("Depositer 3 with 0.3 sol", async () => {
  //   const depositAmount = new anchor.BN(300_000_000); // 20000000 lamports

  //   const tx = await program.methods
  //     .deposit(new anchor.BN(depositAmount))
  //     .accounts({
  //       master: masterPda,
  //       userPda: depositerPda3,
  //       addresses: addressesPda,
  //       addr2: PrimaryStakeHolderA.publicKey,
  //       addr3: PrimaryStakeHolderB.publicKey,
  //       addr4: PrimaryStakeHolderC.publicKey,
  //       buyer: depositer3.publicKey,
  //       topDepositor0: null,
  //       topDepositor1: null,
  //       topDepositor2: null,
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     }).signers([depositer3]).rpc({ skipPreflight: true });

  //   await program.provider.connection.confirmTransaction(tx, 'finalized');

  //   console.log("Depositer 3 Deposit transaction signature:", tx);

  // });

  //  it("Testing Claim feature for depositer 1", async () => {
  //   let signerBalanceBefore = await provider.connection.getBalance(depositer1.publicKey);
  //   console.log("Claimer balance before claim:", signerBalanceBefore);
  //   const tx = await program.methods.claimUserDeposit()
  //     .accounts({
  //       master: masterPda,
  //       user: depositerPda1,
  //       claimer: depositer1.publicKey
  //     }).signers([depositer1]).rpc({ skipPreflight: true });
  //   await program.provider.connection.confirmTransaction(tx, 'finalized');
  //   console.log("Transaction signature for claim:", tx);
  //   let signerBalanceAfter = await provider.connection.getBalance(depositer1.publicKey);
  //   console.log("Claimer balance after claim:", signerBalanceAfter);
  // });

  // it("Testing Claim feature for depositer 2", async () => {
  //   let BalanceBefore = await provider.connection.getBalance(depositer2.publicKey);
  //   console.log("Claimer balance before claim:", BalanceBefore);
  //   const tx = await program.methods.claimUserDeposit()
  //     .accounts({
  //       master: masterPda,
  //       user: depositerPda2,
  //       claimer: depositer2.publicKey
  //     }).signers([depositer2]).rpc({ skipPreflight: true });
  //   await program.provider.connection.confirmTransaction(tx, 'finalized');
  //   console.log("Transaction signature for claim:", tx);
  //   let BalanceAfter = await provider.connection.getBalance(depositer2.publicKey);
  //   console.log("Claimer balance after claim:", BalanceAfter);
  // });

  // it("Depositer 4 just depositing 0.4 sol to check the top depositors", async () => {
  //   console.log("Top depositors before deposit:")
  //   const masterDataBefore = await program.account.master.fetch(masterPda);
  //   masterDataBefore.topDepositors.map((item) => console.log(item.toBase58()))
  //   const topDepositors = masterDataBefore.topDepositors.map((pk) =>
  //     pk.equals(anchor.web3.PublicKey.default) ? signer.publicKey : pk
  //   );
    
  //   // Pad to ensure 3 entries
  //   while (topDepositors.length < 3) {
  //     topDepositors.push(signer.publicKey); // use dummy signer if not enough
  //   }
  //   const depositAmount = new anchor.BN(400_000_000); // 10000000 lamports

  //   const tx = await program.methods
  //     .deposit(new anchor.BN(depositAmount))
  //     .preInstructions([
  //       ComputeBudgetProgram.setComputeUnitLimit({ units: 250_000 }),
  //     ])
  //     .accounts({
  //       master: masterPda,
  //       userPda: depositerPda4,
  //       addresses: addressesPda,
  //       addr2: PrimaryStakeHolderA.publicKey,
  //       addr3: PrimaryStakeHolderB.publicKey,
  //       addr4: PrimaryStakeHolderC.publicKey,
  //       topDepositor0: topDepositors[0],
  //       topDepositor1: topDepositors[1],
  //       topDepositor2: topDepositors[2],
  //       buyer: depositer4.publicKey,
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     }).signers([depositer4]).rpc({ skipPreflight: true });

  //   await program.provider.connection.confirmTransaction(tx, 'finalized');

  //   console.log("Depositor 4 Deposit transaction signature:", tx);
  //   ///Hint: To find updated top depositors,warp slot to 9000 more and then hit the deposit() with higher sol than the previous one.

  // });

  // it("Testing timer increment logic after game start", async () => {


  //   // Make a deposit to trigger timer increment
  //   const depositAmount = new anchor.BN(100_000_000); // 0.1 SOL
  //   const depositTx = await program.methods
  //     .deposit(depositAmount)
  //     .accounts({
  //       master: masterPda,
  //       userPda: depositerPda1,
  //       addresses: addressesPda,
  //       gameState: gameState,
  //       addr2: PrimaryStakeHolderA.publicKey,
  //       addr3: PrimaryStakeHolderB.publicKey,
  //       addr4: PrimaryStakeHolderC.publicKey,
  //       buyer: depositer1.publicKey,
  //       topDepositor0: null,
  //       topDepositor1: null,
  //       topDepositor2: null,
  //       feedAccount: new anchor.web3.PublicKey("99B2bTijsU6f1GCT73HmdR7HCFFjGMBcPZY6jZ96ynrR"),
  //       chainlinkProgram: new anchor.web3.PublicKey("HEvSKofvBgfaexv23kMabbYqxasxU3mQ4ibBMEmJWHny"),
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     }).signers([depositer1]).rpc({ skipPreflight: true });

  //   await program.provider.connection.confirmTransaction(depositTx, 'finalized');
  //   console.log("Made deposit with transaction:", depositTx);

  //   // Check if start_sec was incremented
  //  let masterData = await program.account.master.fetch(masterPda);
  //   console.log("Updated start_sec:", masterData.startSec.toString());
  // });

 

  // it("Testing Stakeholders Addresses with claim their allocation", async () => {
  //   const tx = await program.methods.initializeStakeholdersAddresses([stakeholderA.publicKey, stakeholderB.publicKey], [50, 50])
  //     .accounts({
  //       master: masterPda,
  //       addresses: addressesPda,
  //       signer: signer.publicKey,
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     }).signers([signer]).rpc({ skipPreflight: true });
  //   await program.provider.connection.confirmTransaction(tx, 'finalized');
  //   console.log("Transaction signature for init stakeholders addresses:", tx);


  //   const addressesAcct = await program.account.addresses.fetch(addressesPda);

  //   console.log("Addresses Account Data:", {
  //     addr1: addressesAcct.addr1.map((addr: any) => ({
  //       address: addr.address.toBase58(),
  //       claimable: addr.claimable.toString(),
  //       percentage: addr.per.toString(),
  //     })),
  //     addr2: addressesAcct.addr2.toBase58(),
  //     addr3: addressesAcct.addr3.toBase58(),
  //     addr4: addressesAcct.addr4.toBase58(),
  //   });
  //   const depositLamports = new anchor.BN(100_000_000);

  //   const tx2 = await program.methods
  //     .deposit(new anchor.BN(depositLamports))
  //     .accounts({
  //       master: masterPda,
  //       userPda: stakeholderAPda,
  //       addresses: addressesPda,
  //       addr2: PrimaryStakeHolderA.publicKey,
  //       addr3: PrimaryStakeHolderB.publicKey,
  //       addr4: PrimaryStakeHolderC.publicKey,
  //       topDepositor0: null,
  //       topDepositor1: null,
  //       topDepositor2: null,
  //       buyer: stakeholderA.publicKey,
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     })
  //     .signers([stakeholderA]).rpc({ skipPreflight: true });
  //   await program.provider.connection.confirmTransaction(tx2, 'finalized');
  //   console.log("Transaction signature for Deposit:", tx2);


  //   const balanceBefore = await provider.connection.getBalance(stakeholderA.publicKey);
  //   console.log("Balance before claim:", balanceBefore);
  //   let threw = false;
  //   try {
  //     await program.methods
  //       .claimStakeholderAllocation()
  //       .accounts({
  //         master: masterPda,
  //         addresses: addressesPda,
  //         signer: stakeholderA.publicKey,
  //         systemProgram: anchor.web3.SystemProgram.programId,
  //       })
  //       .signers([stakeholderA])
  //       .rpc({ skipPreflight: true });
  //   } catch (err: any) {
  //     threw = true;
  //     const msg = err.error?.errorMessage || err.toString();
  //     assert.match(msg, /Game has not started yet/i, "should hit GameNotStarted error");
  //   }
  //   assert.isTrue(threw, "transaction should fail with GameNotStarted");

  //   const balanceAfter = await provider.connection.getBalance(stakeholderA.publicKey);
  //   console.log("Balance after claim:", balanceAfter);
  // });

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
