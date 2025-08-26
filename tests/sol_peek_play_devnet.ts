// import * as anchor from "@coral-xyz/anchor";
// import { Program } from "@coral-xyz/anchor";
// import { SolPeekPlay } from "../target/types/sol_peek_play";
// import * as fs from "fs";
// import NodeWallet from "@coral-xyz/anchor/dist/cjs/nodewallet";
// import * as bs58 from "bs58";
// import * as dotenv from "dotenv";
// import { ComputeBudgetProgram, SystemProgram } from "@solana/web3.js";

// dotenv.config();

// describe("sol_peek_play – devnet", () => {
//   const provider = anchor.AnchorProvider.env();
//   anchor.setProvider(provider);

//   const idl = JSON.parse(fs.readFileSync("target/idl/sol_peek_play.json", "utf-8"));
//   const programId = "8sQ5cE96XH179YxdGn7DrkEbqJYETHHfz8FApowWUCvY";
//   const program = new Program(idl, programId, provider) as Program<SolPeekPlay>;

//   const secretKey2 = bs58.default.decode(process.env.PRIVATE_KEY1!);
//   const secretKey3 = bs58.default.decode(process.env.PRIVATE_KEY2!);
//   const secretKey4 = bs58.default.decode(process.env.PRIVATE_KEY3!);

//   const PrimaryStakeHolderA = anchor.web3.Keypair.fromSecretKey(secretKey2);
//   const PrimaryStakeHolderB = anchor.web3.Keypair.fromSecretKey(secretKey3);
//   const PrimaryStakeHolderC = anchor.web3.Keypair.fromSecretKey(secretKey4);

//   const depositer1 = anchor.web3.Keypair.generate();
//   const depositer2 = anchor.web3.Keypair.generate();
//   const depositer3 = anchor.web3.Keypair.generate();
//   const depositer4 = anchor.web3.Keypair.generate();
//   const depositer5 = anchor.web3.Keypair.generate();
//   const depositer6 = anchor.web3.Keypair.generate();
//   const depositer7 = anchor.web3.Keypair.generate();
//   const depositer8 = anchor.web3.Keypair.generate();
//   const depositer9 = anchor.web3.Keypair.generate();
//   const depositer10 = anchor.web3.Keypair.generate();
  
//   const stakeholderA = anchor.web3.Keypair.generate();
//   const stakeholderB = anchor.web3.Keypair.generate();
//   const stakeholderC = anchor.web3.Keypair.generate();
//   const stakeholderD = anchor.web3.Keypair.generate();
//   const stakeholderE = anchor.web3.Keypair.generate();
//   const stakeholderF = anchor.web3.Keypair.generate();
//   const stakeholderG = anchor.web3.Keypair.generate();
//   const stakeholderH = anchor.web3.Keypair.generate();
//   const stakeholderI = anchor.web3.Keypair.generate();
//   const stakeholderJ = anchor.web3.Keypair.generate();

//   const providerWallet = provider.wallet as NodeWallet;
//   const signer = providerWallet.payer as anchor.web3.Keypair;

//   let masterPda: anchor.web3.PublicKey;
//   let addressesPda: anchor.web3.PublicKey;
//   let gameState: anchor.web3.PublicKey;
//   let depositerPda1: anchor.web3.PublicKey;
//   let depositerPda2: anchor.web3.PublicKey;
//   let depositerPda3: anchor.web3.PublicKey;
//   let depositerPda4: anchor.web3.PublicKey;
//   let depositerPda5: anchor.web3.PublicKey;
//   let depositerPda6: anchor.web3.PublicKey;
//   let depositerPda7: anchor.web3.PublicKey;
//   let depositerPda8: anchor.web3.PublicKey;
//   let depositerPda9: anchor.web3.PublicKey;
//   let depositerPda10: anchor.web3.PublicKey;

//   let stakeholderAPda: anchor.web3.PublicKey;
//   let stakeholderBPda: anchor.web3.PublicKey;
//   let stakeholderCPda: anchor.web3.PublicKey;
//   let stakeholderDPda: anchor.web3.PublicKey;
//   let stakeholderEPda: anchor.web3.PublicKey;
//   let stakeholderFPda: anchor.web3.PublicKey;
//   let stakeholderGPda: anchor.web3.PublicKey;
//   let stakeholderHPda: anchor.web3.PublicKey;
//   let stakeholderIPda: anchor.web3.PublicKey;
//   let stakeholderJPda: anchor.web3.PublicKey;

//   const masterSeed = "master001";
//   const addressSeed = "address001";
//   const gameSeed = "game001";
//   const userSeed = "user_seed";


//   before(async () => {


//     const helperWallets = [
//       // PrimaryStakeHolderA,
//       // PrimaryStakeHolderB,
//       // PrimaryStakeHolderC,
//       depositer1,
//       depositer2,
//       depositer3,
//       depositer4,
//       depositer5,
//       depositer6,
//       depositer7,
//       depositer8,
//       depositer9,
//       depositer10,
// ];

//     const fundingTx = new anchor.web3.Transaction();
//     for (const kp of helperWallets) {
//       fundingTx.add(
//         SystemProgram.transfer({
//           fromPubkey: signer.publicKey,
//           toPubkey: kp.publicKey,
//           lamports: 1 * anchor.web3.LAMPORTS_PER_SOL,
//         })
//       );
//     }

//     await anchor.web3.sendAndConfirmTransaction(provider.connection, fundingTx, [signer]);
//     console.log("Funded helper wallets from signer");

//     // 1.3 – Derive PDAs
//     [masterPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(masterSeed)],
//       program.programId
//     );
//     [addressesPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(addressSeed)],
//       program.programId
//     );
//     [gameState] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(gameSeed)],
//       program.programId
//     );

//     [depositerPda1] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer1.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda2] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer2.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda3] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer3.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda4] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer4.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda5] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer5.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda6] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer6.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda7] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer7.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda8] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer8.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda9] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer9.publicKey.toBuffer()],
//       program.programId
//     );
//     [depositerPda10] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), depositer10.publicKey.toBuffer()],
//       program.programId
//     );

//     [stakeholderAPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderA.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderBPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderB.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderCPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderC.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderDPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderD.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderEPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderE.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderFPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderF.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderGPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderG.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderHPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderH.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderIPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderI.publicKey.toBuffer()],
//       program.programId
//     );
//     [stakeholderJPda] = await anchor.web3.PublicKey.findProgramAddress(
//       [Buffer.from(userSeed), stakeholderJ.publicKey.toBuffer()],
//       program.programId
//     );

//     console.log("Master PDA:", masterPda.toBase58());
//     console.log("Addresses PDA:", addressesPda.toBase58());
//   });


//   it("Initialises the program", async () => {
//     const decimals = 8;
//     const solAllTimeHighFloat = 293.31;
//     const multiplier = 10 ** decimals;
//     const solAllTimeHighInteger = Math.floor(solAllTimeHighFloat * multiplier);
//     const solAllTimeHighBN = new anchor.BN(solAllTimeHighInteger);

//   const tx =  await program.methods
//       .initialize(solAllTimeHighBN)
//       .accounts({
//         master: masterPda,
//         addresses: addressesPda,
//         gameState,
//         signer: signer.publicKey,
//         feedAccount: new anchor.web3.PublicKey(
//           "99B2bTijsU6f1GCT73HmdR7HCFFjGMBcPZY6jZ96ynrR"
//         ),
//         chainlinkProgram: new anchor.web3.PublicKey(
//           "HEvSKofvBgfaexv23kMabbYqxasxU3mQ4ibBMEmJWHny"
//         ),
//         systemProgram: SystemProgram.programId,
//       } as any)
//       .rpc();

//       console.log("Initialisation transaction signature:", tx);
//   });

//   it("Testing Stakeholders Addresses with claim their allocation", async () => {
//     let stakeholders10Array = [
//       stakeholderA.publicKey,
//       stakeholderB.publicKey,
//       stakeholderC.publicKey,
//       stakeholderD.publicKey,
//       stakeholderE.publicKey,
//       stakeholderF.publicKey,
//       stakeholderG.publicKey,
//       stakeholderH.publicKey,
//       stakeholderI.publicKey,
//       stakeholderJ.publicKey,
//     ];
//     let customPercentageArray = [10, 10, 10, 10, 10, 10, 10, 10, 10, 10];
//     const tx = await program.methods.initializeStakeholdersAddresses(stakeholders10Array, customPercentageArray)
//       .accounts({
//         master: masterPda,
//         addresses: addressesPda,
//         signer: signer.publicKey,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([signer]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Transaction signature for init stakeholders addresses:", tx);

//   });


//   it("Depositor 1 deposits 0.1 SOL", async () => {
//     const depositAmount = new anchor.BN(0.1 * anchor.web3.LAMPORTS_PER_SOL);
//     const tx = await program.methods
//       .deposit(depositAmount)
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda1,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer1.publicKey,
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: SystemProgram.programId,
//       })
//       .signers([depositer1])
//       .rpc({ skipPreflight: true });
//     await provider.connection.confirmTransaction(tx, "finalized");
//     console.log("Depositor 1 deposit transaction signature:", tx);
//     const addressesAcct = await program.account.addresses.fetch(addressesPda);

//     console.log("Stakeholders Addresses Data after depositor 1 deposit:", {
//       addr1: addressesAcct.addr1.map((addr: any) => ({
//         address: addr.address.toBase58(),
//         claimable: addr.claimable.toString(),
//         percentage: addr.per.toString(),
//       }))
//     });
//   });

//   it("Testing Stakeholders Addresses with claim their allocation after 1 deposit", async () => {
//     console.log("Stakeholder A balance before claim:", await provider.connection.getBalance(stakeholderA.publicKey));
//     const tx = await program.methods.claimStakeholderAllocation()
//       .accounts({
//         master: masterPda,
//         addresses: addressesPda,
//         signer: stakeholderA.publicKey,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([stakeholderA]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Transaction signature for claim stakeholder A allocation:", tx);
//     console.log("Stakeholder A balance after claim:", await provider.connection.getBalance(stakeholderA.publicKey));

//     console.log("Stakeholder B balance before claim:", await provider.connection.getBalance(stakeholderB.publicKey));
//     const tx2 = await program.methods.claimStakeholderAllocation()
//       .accounts({
//         master: masterPda,
//         addresses: addressesPda,
//         signer: stakeholderB.publicKey,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([stakeholderB]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Transaction signature for claim stakeholder B allocation:", tx2);
//     console.log("Stakeholder B balance after claim:", await provider.connection.getBalance(stakeholderB.publicKey));

//   });
 

//   it("Depositer 2 with 0.2 sol", async () => {
//     const depositAmount = new anchor.BN(200_000_000); // 30000000 lamports

//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda2,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer2.publicKey,
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer2]).rpc({ skipPreflight: true });

//     await program.provider.connection.confirmTransaction(tx, 'finalized');

//     console.log("Depositer 2 Deposit transaction signature:", tx);

//   });

//   it("Depositer 3 with 0.3 sol", async () => {
//     const depositAmount = new anchor.BN(300_000_000); // 20000000 lamports

//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda3,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer3.publicKey,
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer3]).rpc({ skipPreflight: true });

//     await program.provider.connection.confirmTransaction(tx, 'finalized');

//     console.log("Depositer 3 Deposit transaction signature:", tx);

//   });

//    it("Testing Claim feature for depositer 1", async () => {
//     let signerBalanceBefore = await provider.connection.getBalance(depositer1.publicKey);
//     console.log("Claimer balance before claim:", signerBalanceBefore);
//     const tx = await program.methods.claimUserDeposit()
//       .accounts({
//         master: masterPda,
//         user: depositerPda1,
//         claimer: depositer1.publicKey
//       }).signers([depositer1]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Transaction signature for claim:", tx);
//     let signerBalanceAfter = await provider.connection.getBalance(depositer1.publicKey);
//     console.log("Claimer balance after claim:", signerBalanceAfter);
//   });

//   it("Testing Claim feature for depositer 2", async () => {
//     let BalanceBefore = await provider.connection.getBalance(depositer2.publicKey);
//     console.log("Claimer balance before claim:", BalanceBefore);
//     const tx = await program.methods.claimUserDeposit()
//       .accounts({
//         master: masterPda,
//         user: depositerPda2,
//         claimer: depositer2.publicKey
//       }).signers([depositer2]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Transaction signature for claim:", tx);
//     let BalanceAfter = await provider.connection.getBalance(depositer2.publicKey);
//     console.log("Claimer balance after claim:", BalanceAfter);
//   });

//   it("Depositer 4 just depositing 0.4 sol to check the top depositors", async () => {
//     console.log("Top depositors before deposit:")
//     const masterDataBefore = await program.account.master.fetch(masterPda);
//     masterDataBefore.topDepositors.map((item) => console.log(item.toBase58()))
//     const topDepositors = masterDataBefore.topDepositors.map((pk) =>
//       pk.equals(anchor.web3.PublicKey.default) ? signer.publicKey : pk
//     );
    
//     while (topDepositors.length < 3) {
//       topDepositors.push(signer.publicKey); // use dummy signer if not enough
//     }
//     const depositAmount = new anchor.BN(400_000_000); // 10000000 lamports

//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .preInstructions([
//         ComputeBudgetProgram.setComputeUnitLimit({ units: 250_000 }),
//       ])
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda4,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         topDepositor0: topDepositors[0],
//         topDepositor1: topDepositors[1],
//         topDepositor2: topDepositors[2],
//         buyer: depositer4.publicKey,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer4]).rpc({ skipPreflight: true });

//     await program.provider.connection.confirmTransaction(tx, 'finalized');

//     console.log("Depositor 4 Deposit transaction signature:", tx);
//     ///Hint: To find updated top depositors,warp slot to 9000 more and then hit the deposit() with higher sol than the previous one.

//   });

//   it("Depositer 5 with 0.5 sol", async () => {
//     const depositAmount = new anchor.BN(500_000_000); // 20000000 lamports

//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda5,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer5.publicKey,
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer5]).rpc({ skipPreflight: true });

//     await program.provider.connection.confirmTransaction(tx, 'finalized');

//     console.log("Depositer 5 Deposit transaction signature:", tx);

//   });

//   it("Depositer 6 with 0.6 sol", async () => {
//     const depositAmount = new anchor.BN(600_000_000); // 20000000 lamports

//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda6,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer6.publicKey,
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer6]).rpc({ skipPreflight: true });

//     await program.provider.connection.confirmTransaction(tx, 'finalized');

//     console.log("Depositer 6 Deposit transaction signature:", tx);

//   });

//   it("Depositer 7 with 0.7 sol", async () => {
//     const depositAmount = new anchor.BN(700_000_000); // 20000000 lamports

//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda7,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer7.publicKey,
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer7]).rpc({ skipPreflight: true });

//     await program.provider.connection.confirmTransaction(tx, 'finalized');

//     console.log("Depositer 7 Deposit transaction signature:", tx);

//   });

//   it("Depositer 8 with 0.8 sol", async () => {
//     const depositAmount = new anchor.BN(800_000_000); // 20000000 lamports

//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .accounts({
//         master: masterPda,    
//         userPda: depositerPda8,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer8.publicKey,    
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer8]).rpc({ skipPreflight: true });

//     await program.provider.connection.confirmTransaction(tx, 'finalized');  
//     console.log("Depositer 8 Deposit transaction signature:", tx);
//   });
//   it("Depositer 9 with 0.9 sol", async () => {
 
//     const depositAmount = new anchor.BN(900_000_000); // 20000000 lamports
//     const tx = await program.methods
//       .deposit(new anchor.BN(depositAmount))
//       .accounts({
//         master: masterPda,
//         userPda: depositerPda9,
//         addresses: addressesPda,
//         addr2: PrimaryStakeHolderA.publicKey,
//         addr3: PrimaryStakeHolderB.publicKey,
//         addr4: PrimaryStakeHolderC.publicKey,
//         buyer: depositer9.publicKey,
//         topDepositor0: null,
//         topDepositor1: null,
//         topDepositor2: null,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([depositer9]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Depositer 9 Deposit transaction signature:", tx);
//   }); 

//   it("Testing Stakeholders Addresses with claim their allocation after 9th deposit", async () => {
//     console.log("Stakeholder C balance before claim:", await provider.connection.getBalance(stakeholderC.publicKey));
//     const tx = await program.methods.claimStakeholderAllocation()
//       .accounts({
//         master: masterPda,
//         addresses: addressesPda,
//         signer: stakeholderC.publicKey,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([stakeholderC]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Transaction signature for claim stakeholder C allocation:", tx);
//     console.log("Stakeholder C balance after claim:", await provider.connection.getBalance(stakeholderC.publicKey));

//     console.log("Stakeholder D balance before claim:", await provider.connection.getBalance(stakeholderD.publicKey));
//     const tx2 = await program.methods.claimStakeholderAllocation()
//       .accounts({
//         master: masterPda,
//         addresses: addressesPda,
//         signer: stakeholderD.publicKey,
//         systemProgram: anchor.web3.SystemProgram.programId,
//       }).signers([stakeholderD]).rpc({ skipPreflight: true });
//     await program.provider.connection.confirmTransaction(tx, 'finalized');
//     console.log("Transaction signature for claim stakeholder D allocation:", tx2);
//     console.log("Stakeholder D balance after claim:", await provider.connection.getBalance(stakeholderD.publicKey));

//   });

// });
