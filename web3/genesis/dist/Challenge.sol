// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

contract Challenge {
    bool public unlocked;

    constructor() {
        unlocked = false;
    }

    function unlock() external {
        unlocked = true;
    }

    function isSolved() external view returns (bool) {
        return unlocked;
    }
}