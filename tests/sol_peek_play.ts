import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolPeekPlay } from "../target/types/sol_peek_play";
import * as fs from 'fs';
import NodeWallet from "@coral-xyz/anchor/dist/cjs/nodewallet";
import * as bs58 from 'bs58';
import * as dotenv from 'dotenv';
import { AddressLookupTableProgram, ComputeBudgetProgram, Keypair, LAMPORTS_PER_SOL, PublicKey, SystemProgram, TransactionInstruction, TransactionMessage, VersionedTransaction } from "@solana/web3.js";
import { assert } from 'chai';
dotenv.config();

describe("sol_peek_play", () => {



  const provider = anchor.AnchorProvider.env();
  const idl = JSON.parse(fs.readFileSync('target/idl/sol_peek_play.json', 'utf-8'));
  const programId = "BbPjzr1dvUJW7KwScRVVbCjYLEuV5wnGauR6d2pEMHbJ";
  const program = new Program(idl, programId, provider) as Program<SolPeekPlay>;

  const secretKey2 = bs58.default.decode(process.env.PRIVATE_KEY1);
  const secretKey3 = bs58.default.decode(process.env.PRIVATE_KEY2);
  const secretKey4 = bs58.default.decode(process.env.PRIVATE_KEY3);

  const addr2 = anchor.web3.Keypair.fromSecretKey(secretKey2);
  const addr3 = anchor.web3.Keypair.fromSecretKey(secretKey3);
  const addr4 = anchor.web3.Keypair.fromSecretKey(secretKey4);
  let masterPda: anchor.web3.PublicKey;
  let addressesPda: anchor.web3.PublicKey;
  let gameState: anchor.web3.PublicKey;
  let signer: anchor.web3.Keypair;
  let wallet: NodeWallet;
  let signerPda1: anchor.web3.PublicKey;
  let userPda2: anchor.web3.PublicKey;
  let userPda3: anchor.web3.PublicKey;
  let userPda4: anchor.web3.PublicKey;
  let stakeholderAPda: anchor.web3.PublicKey;
  let stakeholderBPda: anchor.web3.PublicKey;
  let referrerPda: anchor.web3.PublicKey;
  let referrerOfReferrerPda: anchor.web3.PublicKey;
  let stakeholderA: anchor.web3.Keypair;
  let stakeholderB: anchor.web3.Keypair;
  const masterSeed = "master001";
  const addressSeed = "address001";
  const gameSeed = "game001";
  const userSeed = "user_seed";
  before(async () => {
    wallet = provider.wallet as NodeWallet;
    signer = wallet.payer as anchor.web3.Keypair;

    const tx = new anchor.web3.Transaction();
    stakeholderA = anchor.web3.Keypair.generate();
    stakeholderB = anchor.web3.Keypair.generate();

    tx.add(
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: addr2.publicKey,
        lamports: 2 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: addr3.publicKey,
        lamports: 2 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: addr4.publicKey,
        lamports: 2 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: stakeholderA.publicKey,
        lamports: 2 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: signer.publicKey,
        toPubkey: stakeholderB.publicKey,
        lamports: 2 * anchor.web3.LAMPORTS_PER_SOL,
      }),
    );

    await anchor.web3.sendAndConfirmTransaction(provider.connection, tx, [signer]);
    console.log("Funded addr2, addr3, and addr4");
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


    [userPda2] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), addr2.publicKey.toBuffer()], program.programId
    );
    [userPda3] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), addr3.publicKey.toBuffer()], program.programId
    );
    [userPda4] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), addr4.publicKey.toBuffer()], program.programId
    );
    [stakeholderAPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), stakeholderA.publicKey.toBuffer()], program.programId
    );
    [stakeholderBPda] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from(userSeed), stakeholderB.publicKey.toBuffer()], program.programId
    );
    [referrerPda] = await anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user"), addr3.publicKey.toBuffer()],
      program.programId
    );
    [referrerOfReferrerPda] = await anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user"), addr4.publicKey.toBuffer()],
      program.programId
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


  it("Depositer 1 with 0.1 sol", async () => {
    const depositAmount = new anchor.BN(400_000_000); // 10000000 lamports

    const tx = await program.methods
      .deposit(new anchor.BN(depositAmount))
      .accounts({
        master: masterPda,
        userPda: signerPda1,
        referredBy: null,
        referredByReferrer: null,
        addresses: addressesPda,
        addr2: addr2.publicKey,
        addr3: addr3.publicKey,
        addr4: addr4.publicKey,
        topDepositor0: null,
        topDepositor1: null,
        topDepositor2: null,
        buyer: signer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      }).signers([signer]).rpc({ skipPreflight: true });

    await program.provider.connection.confirmTransaction(tx, 'finalized');

    console.log("Deposit transaction signature:", tx);

  });
  it("Depositer 2 with 0.2 sol", async () => {
    const depositAmount = new anchor.BN(300_000_000); // 10000000 lamports

    const tx = await program.methods
      .deposit(new anchor.BN(depositAmount))
      .accounts({
        master: masterPda,
        userPda: userPda2,
        referredBy: signerPda1,
        referredByReferrer: null,
        addresses: addressesPda,
        addr2: addr2.publicKey,
        addr3: addr3.publicKey,
        addr4: addr4.publicKey,
        buyer: addr2.publicKey,
        topDepositor0: null,
        topDepositor1: null,
        topDepositor2: null,
        systemProgram: anchor.web3.SystemProgram.programId,
      }).signers([addr2]).rpc({ skipPreflight: true });

    await program.provider.connection.confirmTransaction(tx, 'finalized');

    console.log("Deposit transaction signature:", tx);

  });

  it("Depositer 3 with 0.1 sol", async () => {
    const depositAmount = new anchor.BN(200_000_000); // 10000000 lamports

    const tx = await program.methods
      .deposit(new anchor.BN(depositAmount))
      .accounts({
        master: masterPda,
        userPda: userPda3,
        referredBy: userPda2,
        referredByReferrer: signerPda1,
        addresses: addressesPda,
        addr2: addr2.publicKey,
        addr3: addr3.publicKey,
        addr4: addr4.publicKey,
        buyer: addr3.publicKey,
        topDepositor0: null,
        topDepositor1: null,
        topDepositor2: null,
        systemProgram: anchor.web3.SystemProgram.programId,
      }).signers([addr3]).rpc({ skipPreflight: true });

    await program.provider.connection.confirmTransaction(tx, 'finalized');

    console.log("addr3 Deposit transaction signature:", tx);

  });

  it("addr4 just depositing 0.1 sol to check the top depositors", async () => {
    const masterData = await program.account.master.fetch(masterPda);
    masterData.topDepositors.map((item) => console.log(item.toBase58()))
    const depositAmount = new anchor.BN(100_000_000); // 10000000 lamports

    const tx = await program.methods
      .deposit(new anchor.BN(depositAmount))
      .preInstructions([
        ComputeBudgetProgram.setComputeUnitLimit({ units: 250_000 }),
      ])
      .accounts({
        master: masterPda,
        userPda: userPda4,
        referredBy: null,
        referredByReferrer: null,
        addresses: addressesPda,
        addr2: addr2.publicKey,
        addr3: addr3.publicKey,
        addr4: addr4.publicKey,
        topDepositor0: signer.publicKey,
        topDepositor1: addr2.publicKey,
        topDepositor2: addr3.publicKey,
        buyer: addr4.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      }).signers([addr4]).rpc({ skipPreflight: true });

    await program.provider.connection.confirmTransaction(tx, 'finalized');

    console.log("addr4 Deposit transaction signature:", tx);

  });

  it("Testing Stakeholders Addresses with claim their allocation", async () => {
    const tx = await program.methods.initializeStakeholdersAddresses([stakeholderA.publicKey, stakeholderB.publicKey], [50, 50])
      .accounts({
        master: masterPda,
        addresses: addressesPda,
        signer: signer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      }).signers([signer]).rpc({ skipPreflight: true });
    await program.provider.connection.confirmTransaction(tx, 'finalized');
    console.log("Transaction signature for init stakeholders addresses:", tx);


    const addressesAcct = await program.account.addresses.fetch(addressesPda);

    console.log("Addresses Account Data:", {
      addr1: addressesAcct.addr1.map((addr: any) => ({
        address: addr.address.toBase58(),
        claimable: addr.claimable.toString(),
        percentage: addr.per.toString(),
      })),
      addr2: addressesAcct.addr2.toBase58(),
      addr3: addressesAcct.addr3.toBase58(),
      addr4: addressesAcct.addr4.toBase58(),
    });
    const depositLamports = new anchor.BN(100_000_000);

    const tx2 = await program.methods
      .deposit(new anchor.BN(depositLamports))
      .accounts({
        master: masterPda,
        userPda: stakeholderAPda,
        referredBy: null,
        referredByReferrer: null,
        addresses: addressesPda,
        addr2: addr2.publicKey,
        addr3: addr3.publicKey,
        addr4: addr4.publicKey,
        topDepositor0: null,
        topDepositor1: null,
        topDepositor2: null,
        buyer: stakeholderA.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([stakeholderA]).rpc({ skipPreflight: true });
    await program.provider.connection.confirmTransaction(tx2, 'finalized');
    console.log("Transaction signature for Deposit:", tx2);

    const addressesAcct2 = await program.account.addresses.fetch(addressesPda);
    // assert.equal(addressesAcct.addr1.length, 2, "addr1 should contain 2 stakeholders");

    const balanceBefore = await provider.connection.getBalance(stakeholderA.publicKey);
    console.log("Balance before claim:", balanceBefore);
    let threw = false;
    try {
      await program.methods
        .claimAddressAllocation()
        .accounts({
          master: masterPda,
          addresses: addressesPda,
          signer: stakeholderA.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([stakeholderA])
        .rpc({ skipPreflight: true });
    } catch (err: any) {
      threw = true;
      const msg = err.error?.errorMessage || err.toString();
      assert.match(msg, /Game has not started yet/i, "should hit GameNotStarted error");
    }
    assert.isTrue(threw, "transaction should fail with GameNotStarted");

    const balanceAfter = await provider.connection.getBalance(stakeholderA.publicKey);
    console.log("Balance after claim:", balanceAfter);
    // assert.ok(balanceAfter > balanceBefore, "stakeholderA balance should increase after claim");
  });
  //  it("Withdraws addr2 allocation being a referral entirely", async () => {


  //  let tx = await program.methods
  //     .withdrawReferralAllocation()
  //     .accounts({
  //       claimer: addr2.publicKey,
  //       claimerPda: userPda2,
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     })
  //     .signers([addr2])
  //     .rpc({skipPreflight: true});
  //     await program.provider.connection.confirmTransaction(tx, 'finalized');
  //     console.log("addr2 Withdraw transaction signature:", tx);

  // });
  // it("Testing Claim feature", async () => {
  //   const depositId = 1;
  //   const tx = await program.methods.claimUserDeposit(depositId)
  //     .accounts({
  //       master: masterPda,
  //       user: signerPda1,
  //       claimer: signer.publicKey
  //     }).signers([signer]).rpc({ skipPreflight: true });
  //   await program.provider.connection.confirmTransaction(tx, 'finalized');
  //   console.log("Transaction signature for claim:", tx);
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
