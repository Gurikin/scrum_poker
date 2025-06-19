import React from 'react';

const EstimatesBoard = ({ estimates, currentUser, isShown }) => {
  const sortedEstimates = Object.entries(estimates).sort(([userA], [userB]) => userA.localeCompare(userB));
  return (
    <div className="estimates-board">
      <h3>Estimates</h3>
      <div className="estimates-grid">
        {
          sortedEstimates.map(([userName, estimate]) => (
            <ul>
              <li>
                <div key={userName} className="estimate-card">
                  <div className="user-name">{userName}</div>
                  <div className={`estimate-value ${(isShown || userName === currentUser) ? '' : 'hidden'
                    }`}>
                    {(isShown || userName === currentUser) ? estimate : '?'}
                  </div>
                </div>
              </li>
            </ul>
          ))}
      </div>
    </div>
  );
};

export default EstimatesBoard;