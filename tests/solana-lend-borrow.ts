import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaLendBorrow } from "../target/types/solana_lend_borrow";
import { 
  PublicKey, 
  Keypair, 
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  createMint,
  createAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { assert } from "chai";

// Import seed constants for consistency
const SEEDS = {
  LENDING_MARKET: Buffer.from("lending_market"),
  LENDING_MARKET_AUTH: Buffer.from("lending_market_auth"),
  RESERVE: Buffer.from("reserve"),
  LIQUIDITY_SUPPLY: Buffer.from("liquidity_supply"),
  COLLATERAL_MINT: Buffer.from("collateral_mint"),
  COLLATERAL_SUPPLY: Buffer.from("collateral_supply"),
  OBLIGATION: Buffer.from("obligation"),
};

describe("solana-lend-borrow", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const program = anchor.workspace.SolanaLendBorrow as Program<SolanaLendBorrow>;
  const provider = anchor.getProvider();

  // Test accounts
  let authority: Keypair;
  let user: Keypair;
  let tokenMint: PublicKey;
  let userTokenAccount: PublicKey;
  let userCollateralAccount: PublicKey;

  // Program derived addresses
  let lendingMarket: PublicKey;
  let lendingMarketAuthority: PublicKey;
  let reserve: PublicKey;
  let liquidityVault: PublicKey;
  let collateralMint: PublicKey;
  let collateralVault: PublicKey;

  before(async () => {
    // Initialize test accounts
    authority = Keypair.generate();
    user = Keypair.generate();

    // Airdrop SOL to test accounts
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(authority.publicKey, 10 * anchor.web3.LAMPORTS_PER_SOL)
    );
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(user.publicKey, 10 * anchor.web3.LAMPORTS_PER_SOL)
    );

    // Create token mint (e.g., USDC with 6 decimals)
    tokenMint = await createMint(
      provider.connection,
      authority,
      authority.publicKey,
      null,
      6,
      Keypair.generate(),
      undefined,
      TOKEN_PROGRAM_ID
    );

    // Create user token account
    userTokenAccount = await createAccount(
      provider.connection,
      user,
      tokenMint,
      user.publicKey,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    // Mint tokens to user for testing
    await mintTo(
      provider.connection,
      authority,
      tokenMint,
      userTokenAccount,
      authority,
      1000_000_000, // 1000 tokens with 6 decimals
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    // Derive PDAs using centralized seeds
    [lendingMarket] = PublicKey.findProgramAddressSync(
      [SEEDS.LENDING_MARKET],
      program.programId
    );

    [lendingMarketAuthority] = PublicKey.findProgramAddressSync(
      [SEEDS.LENDING_MARKET_AUTH],
      program.programId
    );

    [reserve] = PublicKey.findProgramAddressSync(
      [SEEDS.RESERVE, lendingMarket.toBuffer(), tokenMint.toBuffer()],
      program.programId
    );

    [liquidityVault] = PublicKey.findProgramAddressSync(
      [SEEDS.LIQUIDITY_SUPPLY, lendingMarket.toBuffer(), tokenMint.toBuffer()],
      program.programId
    );

    [collateralMint] = PublicKey.findProgramAddressSync(
      [SEEDS.COLLATERAL_MINT, lendingMarket.toBuffer(), tokenMint.toBuffer()],
      program.programId
    );

    [collateralVault] = PublicKey.findProgramAddressSync(
      [SEEDS.COLLATERAL_SUPPLY, lendingMarket.toBuffer(), tokenMint.toBuffer()],
      program.programId
    );

    console.log("🏗️  Setup complete with centralized seed constants");
  });

  it("Program loads correctly", async () => {
    console.log("Program ID:", program.programId.toString());
    assert.ok(program.programId, "Program should have a valid program ID");
    
    // Check that our instructions are available
    assert.ok(program.methods.initializeLendingMarket, "initializeLendingMarket method should exist");
    assert.ok(program.methods.initReserve, "initReserve method should exist");
    assert.ok(program.methods.depositReserve, "depositReserve method should exist");
    
    console.log("✅ All expected instructions are available");
  });

  it("Initializes lending market", async () => {
    const quoteCurrency = Buffer.alloc(32);
    quoteCurrency.write("USD");

    await program.methods
      .initializeLendingMarket(
        Array.from(quoteCurrency),
        new anchor.BN(1_000_000), // min initial deposit
        new anchor.BN(10_000_000_000), // global borrow cap
        75, // global LTV
        85, // liquidation threshold
        50, // close factor
        500, // liquidation bonus (5%)
        SystemProgram.programId // oracle program (placeholder)
      )
      .accounts({
        authority: authority.publicKey,
        lendingMarket,
        lendingMarketAuthority,
        systemProgram: SystemProgram.programId,
      } as any)
      .signers([authority])
      .rpc();

    // Verify lending market was created
    const lendingMarketAccount = await program.account.lendingMarket.fetch(lendingMarket);
    assert.equal(lendingMarketAccount.globalLtvPct, 75);
    assert.equal(lendingMarketAccount.paused, false);
    
    console.log("✅ Lending market initialized successfully");
    console.log("📊 Lending market bump:", lendingMarketAccount.bump);
  });

  it("Initializes reserve", async () => {
    // Create initial liquidity source for admin
    const initialLiquiditySource = await createAccount(
      provider.connection,
      authority,
      tokenMint,
      authority.publicKey,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    // Mint initial liquidity to admin
    await mintTo(
      provider.connection,
      authority,
      tokenMint,
      initialLiquiditySource,
      authority,
      1_000_000, // 1 token for initial deposit
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    const interestRateConfig = {
      baseRate: new anchor.BN("20000000000000000"), // 2% base rate
      optimalUtilizationRate: new anchor.BN("800000000000000000"), // 80% optimal utilization
      slope1: new anchor.BN("40000000000000000"), // 4% slope1
      slope2: new anchor.BN("600000000000000000"), // 60% slope2
    };

    await program.methods
      .initReserve(
        interestRateConfig,
        80, // LTV
        85, // liquidation threshold
        500, // liquidation bonus
        new anchor.BN(1000_000_000_000), // deposit limit
        new anchor.BN(800_000_000_000) // borrow limit
      )
      .accounts({
        lendingMarketOwner: authority.publicKey,
        lendingMarket,
        lendingMarketAuthority,
        reserve,
        tokenMint,
        liquiditySupplyVault: liquidityVault,
        collateralMint,
        collateralSupplyVault: collateralVault,
        initialLiquiditySource,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        rent: SYSVAR_RENT_PUBKEY,
      } as any)
      .signers([authority])
      .rpc();

    // Verify reserve was created
    const reserveAccount = await program.account.reserve.fetch(reserve);
    assert.equal(reserveAccount.config.loanToValuePct, 80);
    assert.equal(reserveAccount.liquidity.mintPubkey.toString(), tokenMint.toString());
    
    console.log("✅ Reserve initialized successfully");
    console.log("📊 Reserve details:");
    console.log("   - Liquidity mint:", reserveAccount.liquidity.mintPubkey.toString());
    console.log("   - Collateral mint:", reserveAccount.collateral.mintPubkey.toString());
    console.log("   - LTV:", reserveAccount.config.loanToValuePct + "%");
  });

  it("Creates user collateral account and tests deposit", async () => {
    // Create user collateral account after collateral mint is created
    userCollateralAccount = await createAccount(
      provider.connection,
      user,
      collateralMint,
      user.publicKey,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    console.log("✅ User collateral account created");

    // Get the lending market account to get the correct bump
    const lendingMarketAccount = await program.account.lendingMarket.fetch(lendingMarket);
    
    // Create the correct PDA using the stored bump and centralized seeds
    const correctLendingMarketAuthority = PublicKey.createProgramAddressSync(
      [SEEDS.LENDING_MARKET_AUTH, Buffer.from([lendingMarketAccount.bump])],
      program.programId
    );

    console.log("🔑 Using lending market authority:", correctLendingMarketAuthority.toString());
    console.log("🔑 With bump:", lendingMarketAccount.bump);

    // Now test deposit
    const depositAmount = new anchor.BN(100_000_000); // 100 tokens with 6 decimals

    // Get initial balances
    const initialUserBalance = await getAccount(provider.connection, userTokenAccount, undefined, TOKEN_PROGRAM_ID);
    const initialReserve = await program.account.reserve.fetch(reserve);

    console.log("💰 Initial user balance:", initialUserBalance.amount.toString());
    console.log("💰 Initial reserve liquidity:", initialReserve.liquidity.availableAmount.toString());

    await program.methods
      .depositReserve(depositAmount)
      .accounts({
        user: user.publicKey,
        lendingMarket,
        lendingMarketAuthority: correctLendingMarketAuthority,
        reserve,
        reserveLiquidityVault: liquidityVault,
        reserveCollateralMint: collateralMint,
        reserveLiquidityMint: tokenMint,
        userLiquidityAccount: userTokenAccount,
        userCollateralAccount: userCollateralAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
      } as any)
      .signers([user])
      .rpc();

    // Verify the deposit worked
    const finalUserBalance = await getAccount(provider.connection, userTokenAccount, undefined, TOKEN_PROGRAM_ID);
    const finalUserCollateralBalance = await getAccount(provider.connection, userCollateralAccount, undefined, TOKEN_PROGRAM_ID);
    const finalReserve = await program.account.reserve.fetch(reserve);

    console.log("💰 Final user balance:", finalUserBalance.amount.toString());
    console.log("💰 Final user collateral balance:", finalUserCollateralBalance.amount.toString());
    console.log("💰 Final reserve liquidity:", finalReserve.liquidity.availableAmount.toString());

    // Assertions
    assert.equal(
      finalUserBalance.amount.toString(),
      (BigInt(initialUserBalance.amount.toString()) - BigInt(depositAmount.toString())).toString(),
      "User token balance should decrease by deposit amount"
    );

    assert.equal(
      finalUserCollateralBalance.amount.toString(),
      depositAmount.toString(),
      "User should receive collateral tokens equal to deposit (1:1 for first deposit)"
    );

    assert.equal(
      finalReserve.liquidity.availableAmount.toString(),
      (BigInt(initialReserve.liquidity.availableAmount.toString()) + BigInt(depositAmount.toString())).toString(),
      "Reserve available amount should increase"
    );

    console.log("🎉 Deposit functionality works correctly!");
  });

  it("Tests zero amount deposit failure", async () => {
    try {
      // Get the lending market account to get the correct bump
      const lendingMarketAccount = await program.account.lendingMarket.fetch(lendingMarket);
      
      // Create the correct PDA using the stored bump and centralized seeds
      const correctLendingMarketAuthority = PublicKey.createProgramAddressSync(
        [SEEDS.LENDING_MARKET_AUTH, Buffer.from([lendingMarketAccount.bump])],
        program.programId
      );

      await program.methods
        .depositReserve(new anchor.BN(0))
        .accounts({
          user: user.publicKey,
          lendingMarket,
          lendingMarketAuthority: correctLendingMarketAuthority,
          reserve,
          reserveLiquidityVault: liquidityVault,
          reserveCollateralMint: collateralMint,
          reserveLiquidityMint: tokenMint,
          userLiquidityAccount: userTokenAccount,
          userCollateralAccount: userCollateralAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
        } as any)
        .signers([user])
        .rpc();
      
      assert.fail("Should have failed with zero amount");
    } catch (error) {
      assert.include(error.toString(), "InvalidAmount");
      console.log("✅ Correctly rejected zero deposit amount");
    }
  });

  it("Tests second deposit with same exchange rate", async () => {
    const secondDepositAmount = new anchor.BN(50_000_000); // 50 tokens

    // Get the lending market account to get the correct bump
    const lendingMarketAccount = await program.account.lendingMarket.fetch(lendingMarket);
    
    // Create the correct PDA using the stored bump and centralized seeds
    const correctLendingMarketAuthority = PublicKey.createProgramAddressSync(
      [SEEDS.LENDING_MARKET_AUTH, Buffer.from([lendingMarketAccount.bump])],
      program.programId
    );

    // Get reserve state before second deposit
    const reserveBefore = await program.account.reserve.fetch(reserve);
    const userCollateralBefore = await getAccount(provider.connection, userCollateralAccount, undefined, TOKEN_PROGRAM_ID);
    
    console.log("📊 Before second deposit:");
    console.log("   - Reserve liquidity:", reserveBefore.liquidity.availableAmount.toString());
    console.log("   - User collateral balance:", userCollateralBefore.amount.toString());

    await program.methods
      .depositReserve(secondDepositAmount)
      .accounts({
        user: user.publicKey,
        lendingMarket,
        lendingMarketAuthority: correctLendingMarketAuthority,
        reserve,
        reserveLiquidityVault: liquidityVault,
        reserveCollateralMint: collateralMint,
        reserveLiquidityMint: tokenMint,
        userLiquidityAccount: userTokenAccount,
        userCollateralAccount: userCollateralAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
      } as any)
      .signers([user])
      .rpc();

    const reserveAfter = await program.account.reserve.fetch(reserve);
    const userCollateralAfter = await getAccount(provider.connection, userCollateralAccount, undefined, TOKEN_PROGRAM_ID);

    console.log("📊 After second deposit:");
    console.log("   - Reserve liquidity:", reserveAfter.liquidity.availableAmount.toString());
    console.log("   - User collateral balance:", userCollateralAfter.amount.toString());
    console.log("   - Total collateral supply:", reserveAfter.collateral.mintTotalSupply.toString());

    // Verify the total collateral supply increased correctly
    assert.equal(
      reserveAfter.collateral.mintTotalSupply.toString(),
      (BigInt(reserveBefore.collateral.mintTotalSupply.toString()) + BigInt(secondDepositAmount.toString())).toString(),
      "Total collateral supply should increase by deposit amount"
    );

    console.log("🎉 Second deposit works correctly!");
    console.log("🏆 ALL DEPOSIT TESTS PASSED WITH CENTRALIZED SEEDS!");
  });
});
